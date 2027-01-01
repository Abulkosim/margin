use super::time::{self, Timestamp};
use super::{
    model::{Account, CoreWindow, UsageWindow, WindowScope},
    notifications::{reset_clock, Clock12h},
    numeral::{self, numbers_rgba, Cell},
    poller,
    ring::{ring_rgba, IconStyle},
    settings::{Settings, TrayMetric, TrayMode, TrayStyle},
};
use crate::runtime::{AppState, Runtime};
use serde::Serialize;
use std::{
    sync::{Arc, Mutex},
    time::Instant,
};
use tauri::{
    image::Image,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager,
};
#[cfg(not(target_os = "macos"))]
use tauri_plugin_positioner::{Position, WindowExt};

#[derive(Default)]
struct Presentation {
    revision: u64,
    pixels: Vec<u8>,
    width: u32,
    tooltip: String,
    #[cfg(target_os = "macos")]
    title: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Reading {
    stale: bool,
    tenths: Option<i32>,
}

impl Reading {
    fn new(amount: Option<f64>, stale: bool) -> Self {
        Self {
            stale,
            tenths: amount
                .filter(|amount| amount.is_finite())
                .map(|amount| (amount.clamp(0.0, 100.0) * 10.0).round() as i32),
        }
    }

    fn amount(self) -> Option<f64> {
        self.tenths.map(|tenths| f64::from(tenths) / 10.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct IconKey {
    size: u32,
    style: IconStyle,
    numbers: bool,
    square: bool,
    readings: Vec<Reading>,
}

impl IconKey {
    fn ring(size: u32, amount: Option<f64>, stale: bool, style: IconStyle) -> Self {
        Self {
            size,
            style,
            numbers: false,
            square: true,
            readings: vec![Reading::new(amount, stale)],
        }
    }

    fn numbers(size: u32, readings: Vec<Reading>, style: IconStyle, square: bool) -> Self {
        Self {
            size,
            style,
            numbers: true,
            square,
            readings,
        }
    }

    fn render(&self) -> (u32, Vec<u8>) {
        if self.numbers {
            let cells: Vec<Cell> = self
                .readings
                .iter()
                .map(|reading| Cell {
                    remaining: reading.amount(),
                    stale: reading.stale,
                })
                .collect();
            return numbers_rgba(self.size, &cells, self.style, self.square);
        }
        let reading = self
            .readings
            .first()
            .copied()
            .unwrap_or(Reading::new(None, false));
        (
            self.size,
            ring_rgba(self.size, reading.amount(), reading.stale, self.style),
        )
    }
}

type Rendered = (u32, Vec<u8>);

fn cached_icon(cache: &mut Option<(IconKey, Rendered)>, key: IconKey) -> (Rendered, bool) {
    if let Some((_, rendered)) = cache.as_ref().filter(|(cached, _)| *cached == key) {
        return (rendered.clone(), false);
    }
    let rendered = key.render();
    *cache = Some((key, rendered.clone()));
    (rendered, true)
}

#[derive(Default)]
pub struct Visibility {
    pub last_blur: Mutex<Option<Instant>>,
    presentation: Mutex<Presentation>,
    icon: Mutex<Option<(IconKey, Rendered)>>,
    pub placement: Mutex<PopoverPlacement>,
    content_height: Mutex<Option<f64>>,
    seen: Mutex<Seen>,
}

#[derive(Default)]
struct Seen {
    shown: bool,
    hidden_at: Option<Instant>,
}

impl Seen {
    fn show(&mut self, visible: bool, now: Instant) -> Option<u64> {
        let hidden_for = match (self.shown, visible, self.hidden_at) {
            (false, _, _) => None,
            (true, true, _) => Some(0),
            (true, false, hidden_at) => hidden_at.map(|hidden_at| {
                u64::try_from(now.saturating_duration_since(hidden_at).as_millis())
                    .unwrap_or(u64::MAX)
            }),
        };
        self.shown = true;
        hidden_for
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PopoverShown {
    hidden_for_ms: Option<u64>,
}

pub fn mark_hidden(app: &AppHandle) {
    if let Ok(mut seen) = app.state::<Visibility>().seen.lock() {
        seen.hidden_at = Some(Instant::now());
    }
}

const POPOVER_WIDTH: f64 = 420.0;
const POPOVER_HEIGHT: f64 = 660.0;
const POPOVER_MIN_HEIGHT: f64 = 200.0;

fn popover_height(requested: Option<f64>) -> f64 {
    requested
        .filter(|height| height.is_finite())
        .map_or(POPOVER_HEIGHT, |height| {
            height.ceil().clamp(POPOVER_MIN_HEIGHT, POPOVER_HEIGHT)
        })
}

#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PopoverPlacement {
    pub revision: u64,
    pub arrow_x: Option<f64>,
}

#[derive(Clone, Copy)]
struct Bounds {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

struct Layout {
    frame: Bounds,
    arrow_x: Option<f64>,
}

fn layout(work: Bounds, anchor: Option<Bounds>, scale: f64, macos: bool, height: f64) -> Layout {
    let anchor = anchor.filter(|rect| rect.width > 0.0 && rect.height > 0.0);
    let width = (POPOVER_WIDTH * scale).round().min(work.width);
    let height = (height * scale).round().min(work.height);
    let (x, y) = match anchor {
        Some(tray) => {
            let above = tray.y - height;
            let y = if macos || above < work.y {
                tray.y + tray.height
            } else {
                above
            };
            (tray.x + tray.width / 2.0 - width / 2.0, y)
        }
        None => (
            work.x + (work.width - width) / 2.0,
            work.y + (work.height - height) / 2.0,
        ),
    };
    let x = x.clamp(work.x, work.x + work.width - width).round();
    let y = y.clamp(work.y, work.y + work.height - height).round();
    let arrow_x = anchor.filter(|_| macos).and_then(|tray| {
        let offset = (tray.x + tray.width / 2.0 - x) / scale;
        (offset >= 26.0 && offset <= width / scale - 26.0).then_some(offset)
    });
    Layout {
        frame: Bounds {
            x,
            y,
            width,
            height,
        },
        arrow_x,
    }
}

#[cfg(any(target_os = "macos", test))]
fn cocoa_layout(work: Bounds, anchor: Option<Bounds>, height: f64) -> Layout {
    let flip = |rect: Bounds| Bounds {
        y: -rect.y - rect.height,
        ..rect
    };
    let placed = layout(flip(work), anchor.map(flip), 1.0, true, height);
    Layout {
        frame: flip(placed.frame),
        arrow_x: placed.arrow_x,
    }
}

#[cfg(target_os = "macos")]
fn place_macos_window(app: &AppHandle, window: &tauri::WebviewWindow, height: f64) -> Option<f64> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSScreen, NSWindow};
    use objc2_foundation::{NSPoint, NSRect, NSSize};

    let mtm = MainThreadMarker::new()?;
    let bounds = |rect: NSRect| Bounds {
        x: rect.origin.x,
        y: rect.origin.y,
        width: rect.size.width,
        height: rect.size.height,
    };
    let pointer = window.ns_window().ok()?;
    // Keep AppKit geometry in points on the main thread, including mixed-DPI moves.
    let native = unsafe { &*pointer.cast::<NSWindow>() };
    let tray_geometry = app.tray_by_id("margin").and_then(|tray| {
        tray.with_inner_tray_icon(move |tray| {
            let mtm = MainThreadMarker::new()?;
            let tray_window = tray.ns_status_item()?.button(mtm)?.window()?;
            let screen = tray_window.screen()?;
            Some((bounds(screen.visibleFrame()), bounds(tray_window.frame())))
        })
        .ok()
        .flatten()
    });
    let (work, anchor) = match tray_geometry {
        Some((work, anchor)) => (work, Some(anchor)),
        None => {
            let screen = native.screen().or_else(|| NSScreen::mainScreen(mtm))?;
            (bounds(screen.visibleFrame()), None)
        }
    };
    let placed = cocoa_layout(work, anchor, height);
    let content_rect = NSRect::new(
        NSPoint::new(placed.frame.x, placed.frame.y),
        NSSize::new(placed.frame.width, placed.frame.height),
    );
    native.setFrame_display(native.frameRectForContentRect(content_rect), true);
    placed.arrow_x
}

fn expired(window: &UsageWindow, now: Timestamp) -> bool {
    window
        .resets_at
        .as_ref()
        .is_some_and(|reset| time::parse(reset).is_some_and(|reset| reset <= now))
}

fn counts(window: &UsageWindow, metric: TrayMetric, now: Timestamp) -> bool {
    let kind = window.core();
    match metric {
        TrayMetric::All => true,
        TrayMetric::Core => kind.is_some() && !expired(window, now),
        TrayMetric::Session => kind == Some(CoreWindow::Session) && !expired(window, now),
        TrayMetric::Weekly => kind == Some(CoreWindow::Weekly) && !expired(window, now),
    }
}

pub fn limiting_window(
    account: &Account,
    metric: TrayMetric,
    now: Timestamp,
) -> Option<&UsageWindow> {
    let snapshot = account.snapshot.as_ref()?;
    let most_used = |metric| {
        snapshot
            .windows
            .iter()
            .filter(|window| {
                window.used_percent.is_finite()
                    && !snapshot.unread_since_reset(window, now)
                    && counts(window, metric, now)
            })
            .max_by(|left, right| left.used_percent.total_cmp(&right.used_percent))
    };
    most_used(metric).or_else(|| most_used(TrayMetric::All))
}

fn remaining(account: &Account, metric: TrayMetric, now: Timestamp) -> Option<f64> {
    limiting_window(account, metric, now).map(|window| 100.0 - window.used_percent)
}

pub fn stale(account: &Account, settings: &Settings, now: Timestamp) -> bool {
    if account.error.as_ref().is_some_and(|error| {
        account.snapshot.is_none()
            || !matches!(error.kind.as_str(), "rateLimited" | "credentialsChanged")
    }) {
        return true;
    }
    account.snapshot.as_ref().is_some_and(|snapshot| {
        let old = time::parse(&snapshot.fetched_at).is_none_or(|fetched| {
            (now - fetched).as_secs() > (settings.idle_poll_interval_seconds * 2).max(180) as i64
        });
        // A model or extra window whose reset passed outdates only itself; the
        // card shows it as pending. Core windows speak for the account.
        let has_core = snapshot
            .windows
            .iter()
            .any(|window| window.scope() == WindowScope::Core);
        old || snapshot
            .windows
            .iter()
            .filter(|window| !has_core || window.scope() == WindowScope::Core)
            .any(|window| {
                window
                    .resets_at
                    .as_ref()
                    .is_some_and(|reset| time::parse(reset).is_none_or(|reset| reset <= now))
            })
    })
}

pub fn selected<'a>(
    accounts: &'a [Account],
    settings: &Settings,
    now: Timestamp,
) -> Option<&'a Account> {
    if settings.tray_mode == TrayMode::Pinned {
        if let Some(account) = settings
            .pinned_account_id
            .as_ref()
            .and_then(|id| accounts.iter().find(|account| &account.id == id))
        {
            return Some(account);
        }
    }
    accounts
        .iter()
        .filter(|account| !stale(account, settings, now))
        .filter_map(|account| {
            remaining(account, settings.tray_metric, now).map(|value| (account, value))
        })
        .min_by(|left, right| left.1.total_cmp(&right.1))
        .map(|(account, _)| account)
        .or_else(|| accounts.first())
}

fn icon_style() -> IconStyle {
    if cfg!(target_os = "macos") {
        IconStyle::Template
    } else {
        taskbar_style()
    }
}

#[cfg(windows)]
fn taskbar_style() -> IconStyle {
    let light = windows_registry::CURRENT_USER
        .open(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .and_then(|key| key.get_u32("SystemUsesLightTheme"))
        .is_ok_and(|value| value == 1);
    if light {
        IconStyle::LightTaskbar
    } else {
        IconStyle::DarkTaskbar
    }
}

#[cfg(not(windows))]
fn taskbar_style() -> IconStyle {
    IconStyle::DarkTaskbar
}

const BAR_NUMBER_HEIGHT: u32 = 44;

fn icon_size(app: &AppHandle, numbers: bool) -> u32 {
    if cfg!(target_os = "macos") {
        return if numbers { BAR_NUMBER_HEIGHT } else { 36 };
    }
    let scale = app
        .primary_monitor()
        .ok()
        .flatten()
        .map_or(1.0, |monitor| monitor.scale_factor());
    (16.0 * scale).round().clamp(16.0, 64.0) as u32
}

pub fn percent_label(amount: f64) -> String {
    numeral::label(amount)
}

/// The accounts the tray draws: one, or with "Every account" each of the first few in
/// Accounts order. Only a menu bar has room for more than one number.
pub fn shown<'a>(
    accounts: &'a [Account],
    settings: &Settings,
    now: Timestamp,
    wide: bool,
) -> Vec<&'a Account> {
    if wide && settings.tray_mode == TrayMode::All && settings.tray_style == TrayStyle::Number {
        return accounts.iter().take(numeral::MAX_CELLS).collect();
    }
    selected(accounts, settings, now).into_iter().collect()
}

fn reading(account: &Account, settings: &Settings, now: Timestamp) -> Reading {
    Reading::new(
        remaining(account, settings.tray_metric, now),
        stale(account, settings, now),
    )
}

fn icon_key(
    size: u32,
    accounts: &[&Account],
    settings: &Settings,
    now: Timestamp,
    style: IconStyle,
    wide: bool,
) -> IconKey {
    let readings: Vec<Reading> = accounts
        .iter()
        .map(|account| reading(account, settings, now))
        .collect();
    match settings.tray_style {
        TrayStyle::Number => IconKey::numbers(size, readings, style, !wide),
        TrayStyle::Ring => {
            let reading = readings
                .first()
                .copied()
                .unwrap_or(Reading::new(None, false));
            IconKey::ring(size, reading.amount(), reading.stale, style)
        }
    }
}

fn summary_tooltip(accounts: &[&Account], settings: &Settings, now: Timestamp) -> String {
    let parts: Vec<String> = accounts
        .iter()
        .map(|account| {
            let label: String = account.label.chars().take(32).collect();
            match remaining(account, settings.tray_metric, now) {
                Some(amount) if stale(account, settings, now) => {
                    format!("{label} {}% last known", percent_label(amount))
                }
                Some(amount) => format!("{label} {}%", percent_label(amount)),
                None => format!("{label} unavailable"),
            }
        })
        .collect();
    format!("Margin · {} · remaining", parts.join(" · "))
}

/// How long ago a timestamp was, in the popover's wording.
pub fn relative_age(timestamp: &str, now: Timestamp) -> Option<String> {
    let at = time::parse(timestamp)?;
    let seconds = (now - at).as_secs().max(0);
    let (minutes, hours) = (seconds / 60, seconds / 3600);
    Some(if seconds < 10 {
        "just now".to_owned()
    } else if seconds < 60 {
        format!("{seconds}s ago")
    } else if minutes < 60 {
        format!("{minutes}m ago")
    } else if hours < 24 {
        format!("{hours}h ago")
    } else {
        format!("{}d ago", hours / 24)
    })
}

/// The status of an account whose token expired on disk, or `None` for any other account.
pub fn idle_note(account: &Account, now: Timestamp) -> Option<String> {
    account
        .error
        .as_ref()
        .filter(|error| error.token_expired())?;
    Some(
        match account
            .snapshot
            .as_ref()
            .and_then(|snapshot| relative_age(&snapshot.fetched_at, now))
        {
            Some(age) => format!("idle, last read {age}"),
            None => "idle, no reading yet".to_owned(),
        },
    )
}

/// Names the most relevant window whose reset passed with no reading since.
pub fn unread_reset_note(account: &Account, now: Timestamp, clock: Clock12h) -> Option<String> {
    let snapshot = account.snapshot.as_ref()?;
    let unread = |window: &&UsageWindow| snapshot.unread_since_reset(window, now);
    let window = snapshot
        .windows
        .iter()
        .filter(|window| window.scope() == WindowScope::Core)
        .find(unread)
        .or_else(|| snapshot.windows.iter().find(unread))?;
    let reset = time::parse(window.resets_at.as_deref()?)?;
    Some(format!(
        "{} reset {}, not read since",
        window.label.chars().take(64).collect::<String>(),
        reset_clock(reset, now, clock)
    ))
}

#[cfg(target_os = "macos")]
fn set_tabular_title(tray: &tauri::tray::TrayIcon, title: Option<&str>) -> bool {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSFont, NSFontWeightRegular};

    if tray.set_title(title).is_err() {
        return false;
    }
    let _ = tray.with_inner_tray_icon(|tray| {
        let mtm = MainThreadMarker::new()?;
        let button = tray.ns_status_item()?.button(mtm)?;
        let size = NSFont::menuBarFontOfSize(0.0).pointSize();
        let font =
            NSFont::monospacedDigitSystemFontOfSize_weight(size, unsafe { NSFontWeightRegular });
        button.setFont(Some(&font));
        Some(())
    });
    true
}

fn tooltip(
    account: Option<&Account>,
    window: Option<&UsageWindow>,
    is_stale: bool,
    now: Timestamp,
    clock: Clock12h,
) -> String {
    let Some(account) = account else {
        return "Margin · Add an account".into();
    };
    let idle = idle_note(account, now);
    let Some(window) = window else {
        let notes: Vec<String> = [unread_reset_note(account, now, clock), idle]
            .into_iter()
            .flatten()
            .collect();
        if notes.is_empty() {
            return format!("Margin · {} · usage unavailable", account.label);
        }
        return format!("Margin · {} · {}", account.label, notes.join(" · "));
    };
    let reset = window
        .resets_at
        .as_deref()
        .and_then(time::parse)
        .filter(|reset| *reset > now)
        .map(|reset| format!(" · resets {}", reset_clock(reset, now, clock)))
        .unwrap_or_default();
    let status = match idle {
        Some(idle) => format!(" · {idle}"),
        None if is_stale => " · last known".to_owned(),
        None => String::new(),
    };
    let incomplete = if account
        .snapshot
        .as_ref()
        .is_some_and(|snapshot| snapshot.incomplete)
    {
        " · incomplete"
    } else {
        ""
    };
    format!(
        "Margin · {} · {} {}% remaining{reset}{status}{incomplete}",
        account.label,
        window.label.chars().take(64).collect::<String>(),
        percent_label(100.0 - window.used_percent),
    )
}

pub fn update(app: &AppHandle, state: &AppState) {
    let now = time::now();
    let settings = &state.settings;
    let wide = cfg!(target_os = "macos");
    let accounts = shown(&state.accounts, settings, now, wide);
    let account = accounts.first().copied();
    let window = account.and_then(|account| limiting_window(account, settings.tray_metric, now));
    let is_stale = account.is_some_and(|account| stale(account, settings, now));
    let numbers = settings.tray_style == TrayStyle::Number;
    let size = icon_size(app, numbers);
    let key = icon_key(size, &accounts, settings, now, icon_style(), wide);
    let (width, pixels) = match app.state::<Visibility>().icon.lock() {
        Ok(mut cache) => cached_icon(&mut cache, key).0,
        Err(_) => key.render(),
    };
    #[cfg(target_os = "macos")]
    let title = window
        .map(|window| 100.0 - window.used_percent)
        .filter(|_| settings.tray_show_percent && !numbers)
        .map(|amount| format!("{}%", percent_label(amount)));
    let tooltip = if accounts.len() > 1 {
        summary_tooltip(&accounts, settings, now)
    } else {
        tooltip(account, window, is_stale, now, Clock12h::system())
    };
    let revision = state.revision;
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(tray) = handle.tray_by_id("margin") else {
            return;
        };
        let visibility = handle.state::<Visibility>();
        let Ok(mut previous) = visibility.presentation.lock() else {
            return;
        };
        if revision < previous.revision {
            return;
        }
        previous.revision = revision;
        if previous.pixels != pixels || previous.width != width {
            let updated =
                tray.set_icon_templated(Some(Image::new_owned(pixels.clone(), width, size)));
            if updated.is_ok() {
                previous.pixels = pixels;
                previous.width = width;
            }
        }
        if previous.tooltip != tooltip && tray.set_tooltip(Some(&tooltip)).is_ok() {
            previous.tooltip = tooltip;
        }
        #[cfg(target_os = "macos")]
        if previous.title != title && set_tabular_title(&tray, title.as_deref()) {
            previous.title = title;
        }
    });
}

#[cfg(target_os = "macos")]
fn fit_backdrop(window: &tauri::WebviewWindow) {
    use objc2::ClassType;
    use objc2_app_kit::{NSAutoresizingMaskOptions, NSVisualEffectView, NSWindow};
    use objc2_foundation::{NSObjectProtocol, NSPoint, NSRect, NSSize};

    let window = window.clone();
    let handle = window.clone();
    let _ = window.run_on_main_thread(move || {
        let Ok(pointer) = handle.ns_window() else {
            return;
        };
        // Tauri owns this NSWindow; access stays on its main thread while the handle lives.
        let native = unsafe { &*pointer.cast::<NSWindow>() };
        let Some(content) = native.contentView() else {
            return;
        };
        let bounds = content.bounds();
        let frame = NSRect::new(
            NSPoint::new(6.0, if content.isFlipped() { 14.0 } else { 6.0 }),
            NSSize::new(
                (bounds.size.width - 12.0).max(0.0),
                (bounds.size.height - 20.0).max(0.0),
            ),
        );
        for view in content.subviews() {
            if view.isKindOfClass(NSVisualEffectView::class()) {
                view.setAutoresizingMask(
                    NSAutoresizingMaskOptions::ViewWidthSizable
                        | NSAutoresizingMaskOptions::ViewHeightSizable,
                );
                view.setFrame(frame);
            }
        }
        native.invalidateShadow();
    });
}

pub fn show(app: &AppHandle, settings: bool) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || show_on_main_thread(&handle, settings));
}

pub fn fit(app: &AppHandle, height: f64) -> Result<(), String> {
    let height = popover_height(Some(height));
    {
        let visibility = app.state::<Visibility>();
        let mut current = visibility
            .content_height
            .lock()
            .map_err(|_| "Popover size is unavailable.")?;
        if *current == Some(height) {
            return Ok(());
        }
        *current = Some(height);
    }
    let handle = app.clone();
    app.run_on_main_thread(move || {
        if let Some(window) = handle.get_webview_window("main") {
            if window.is_visible().unwrap_or(false) {
                place(&handle, &window);
            }
        }
    })
    .map_err(|_| "Popover size is unavailable.".into())
}

fn place(app: &AppHandle, window: &tauri::WebviewWindow) {
    let height = popover_height(
        app.state::<Visibility>()
            .content_height
            .lock()
            .ok()
            .and_then(|value| *value),
    );
    #[cfg(target_os = "macos")]
    let arrow_x = place_macos_window(app, window, height);
    #[cfg(not(target_os = "macos"))]
    let arrow_x = {
        let position = Position::TrayCenter;
        if window.move_window_constrained(position).is_err() {
            let _ = window.center();
        }
        let anchor = app
            .tray_by_id("margin")
            .and_then(|tray| tray.rect().ok().flatten())
            .map(|rect| {
                (
                    rect.position.to_physical::<f64>(1.0),
                    rect.size.to_physical::<f64>(1.0),
                )
            })
            .filter(|(_, size)| size.width > 0.0 && size.height > 0.0);
        let monitor = anchor
            .and_then(|(position, _)| {
                window
                    .monitor_from_point(position.x, position.y)
                    .ok()
                    .flatten()
            })
            .or_else(|| window.current_monitor().ok().flatten());
        let mut arrow_x = None;
        if let Some(monitor) = monitor {
            let work = monitor.work_area();
            let placed = layout(
                Bounds {
                    x: f64::from(work.position.x),
                    y: f64::from(work.position.y),
                    width: f64::from(work.size.width),
                    height: f64::from(work.size.height),
                },
                anchor.map(|(position, size)| Bounds {
                    x: position.x,
                    y: position.y,
                    width: size.width,
                    height: size.height,
                }),
                monitor.scale_factor(),
                cfg!(target_os = "macos"),
                height,
            );
            let resized = window.set_size(tauri::PhysicalSize::new(
                placed.frame.width as u32,
                placed.frame.height as u32,
            ));
            let positioned = window.set_position(tauri::PhysicalPosition::new(
                placed.frame.x as i32,
                placed.frame.y as i32,
            ));
            if resized.is_ok() && positioned.is_ok() {
                arrow_x = placed.arrow_x;
            }
        }
        arrow_x
    };
    if let Ok(mut placement) = app.state::<Visibility>().placement.lock() {
        placement.revision = placement.revision.saturating_add(1);
        placement.arrow_x = arrow_x;
        let _ = window.emit("popover_placement_changed", placement.clone());
    }
    #[cfg(target_os = "macos")]
    fit_backdrop(window);
}

fn show_on_main_thread(app: &AppHandle, settings: bool) {
    if let Some(window) = app.get_webview_window("main") {
        let visible = window.is_visible().unwrap_or(false);
        place(app, &window);
        let _ = window.show();
        let _ = window.set_focus();
        if settings {
            let _ = app.emit("open_settings", ());
        }
        let hidden_for_ms = app
            .state::<Visibility>()
            .seen
            .lock()
            .ok()
            .and_then(|mut seen| seen.show(visible, Instant::now()));
        let _ = app.emit_to("main", "popover_shown", PopoverShown { hidden_for_ms });
        let runtime = app.state::<Arc<Runtime>>().inner().clone();
        let handle = app.clone();
        tauri::async_runtime::spawn(async move {
            let view = runtime.inner.lock().await.view.clone();
            crate::runtime::publish(&handle, &view);
            poller::refresh_on_open(&runtime).await;
        });
    }
}

pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let show_item = MenuItem::with_id(app, "show", "Open Margin", true, None::<&str>)?;
    let refresh_item = MenuItem::with_id(app, "refresh", "Refresh usage", true, None::<&str>)?;
    let settings_item = MenuItem::with_id(app, "settings", "Settings…", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit Margin", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(
        app,
        &[
            &show_item,
            &refresh_item,
            &settings_item,
            &separator,
            &quit_item,
        ],
    )?;
    TrayIconBuilder::with_id("margin")
        .icon_templated({
            let size = icon_size(app, true);
            let wide = cfg!(target_os = "macos");
            let (width, pixels) = IconKey::numbers(size, Vec::new(), icon_style(), !wide).render();
            Image::new_owned(pixels, width, size)
        })
        .tooltip("Margin · Checking accounts")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show(app, false),
            "settings" => show(app, true),
            "refresh" => {
                let runtime = app.state::<Arc<Runtime>>().inner().clone();
                tauri::async_runtime::spawn(async move {
                    poller::refresh(&runtime).await;
                });
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            let app = tray.app_handle();
            tauri_plugin_positioner::on_tray_event(app, &event);
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let blurred = app
                    .state::<Visibility>()
                    .last_blur
                    .lock()
                    .ok()
                    .and_then(|value| *value)
                    .is_some_and(|time| time.elapsed().as_millis() < 250);
                if let Some(window) = app.get_webview_window("main") {
                    if window.is_visible().unwrap_or(false) || blurred {
                        if window.hide().is_ok() {
                            mark_hidden(app);
                        }
                    } else {
                        show(app, false);
                    }
                }
            }
        })
        .build(app)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{
        model::{AccountSource, Identity, Provider, Snapshot, UsageError, UsageWindow},
        settings::Settings,
    };

    fn account(id: &str, usage: &[f64]) -> Account {
        Account {
            id: id.into(),
            provider: Provider::Claude,
            label: id.into(),
            color: "#ffffff".into(),
            source: AccountSource::Keychain,
            identity: Identity::default(),
            snapshot: Some(Snapshot {
                windows: usage
                    .iter()
                    .enumerate()
                    .map(|(index, used)| UsageWindow {
                        id: format!("window_{index}"),
                        label: "Session".into(),
                        used_percent: *used,
                        resets_at: None,
                        window_seconds: None,
                    })
                    .collect(),
                fetched_at: time::now().to_rfc3339(),
                extra_usage: None,
                reset_grants: None,
                balance: None,
                incomplete: false,
            }),
            error: None,
            refreshing: false,
        }
    }

    #[test]
    fn lowest_remaining_uses_all_windows_and_excludes_stale_accounts() {
        let mut state = AppState {
            revision: 0,
            accounts: vec![account("a", &[10.0, 98.0]), account("b", &[90.0])],
            settings: Settings {
                tray_mode: TrayMode::Lowest,
                ..Settings::default()
            },
            refreshing: false,
            notice: None,
            recovery: false,
            recovered: Vec::new(),
            ignored_sources: Vec::new(),
            switching: Default::default(),
            notification_failed_at: None,
        };
        assert_eq!(
            selected(&state.accounts, &state.settings, time::now())
                .unwrap()
                .id,
            "a"
        );
        state.accounts[0].error = Some(UsageError::new("network", "Offline"));
        assert_eq!(
            selected(&state.accounts, &state.settings, time::now())
                .unwrap()
                .id,
            "b"
        );
        state.settings.tray_mode = TrayMode::Pinned;
        state.settings.pinned_account_id = Some("a".into());
        let pinned = selected(&state.accounts, &state.settings, time::now()).unwrap();
        assert_eq!(pinned.id, "a");
        assert!(stale(pinned, &state.settings, time::now()));
    }

    #[test]
    fn transient_errors_keep_fresh_readings_live() {
        let mut state = AppState {
            revision: 0,
            accounts: vec![account("a", &[10.0])],
            settings: Settings::default(),
            refreshing: false,
            notice: None,
            recovery: false,
            recovered: Vec::new(),
            ignored_sources: Vec::new(),
            switching: Default::default(),
            notification_failed_at: None,
        };
        for kind in ["rateLimited", "credentialsChanged"] {
            state.accounts[0].error = Some(UsageError::new(kind, "Retrying"));
            assert!(!stale(&state.accounts[0], &state.settings, time::now()));
            if let Some(snapshot) = state.accounts[0].snapshot.as_mut() {
                snapshot.fetched_at = (time::now() - time::hours(1)).to_rfc3339();
            }
            assert!(stale(&state.accounts[0], &state.settings, time::now()));
            state.accounts[0].snapshot = None;
            assert!(stale(&state.accounts[0], &state.settings, time::now()));
            state.accounts[0] = account("a", &[10.0]);
        }
    }

    fn windowed(id: &str, windows: &[(&str, f64, Option<i64>)]) -> Account {
        let mut account = account(id, &[]);
        if let Some(snapshot) = account.snapshot.as_mut() {
            snapshot.windows = windows
                .iter()
                .map(|(id, used, reset_hours)| UsageWindow {
                    id: (*id).into(),
                    label: (*id).into(),
                    used_percent: *used,
                    resets_at: reset_hours
                        .map(|hours| (time::now() + time::hours(hours)).to_rfc3339()),
                    window_seconds: None,
                })
                .collect();
        }
        account
    }

    #[test]
    fn only_core_resets_make_an_account_stale() {
        let settings = Settings::default();
        let now = time::now();
        let model_elapsed = windowed(
            "a",
            &[
                ("five_hour", 10.0, Some(2)),
                ("seven_day", 20.0, Some(48)),
                ("seven_day_opus", 0.0, Some(-1)),
            ],
        );
        assert!(!stale(&model_elapsed, &settings, now));
        let session_elapsed = windowed(
            "a",
            &[("five_hour", 10.0, Some(-1)), ("seven_day", 20.0, Some(48))],
        );
        assert!(stale(&session_elapsed, &settings, now));
        let model_only = windowed("a", &[("seven_day_opus", 10.0, Some(-1))]);
        assert!(stale(&model_only, &settings, now));
    }

    fn limiting_id(account: &Account, metric: TrayMetric) -> Option<&str> {
        limiting_window(account, metric, time::now()).map(|window| window.id.as_str())
    }

    #[test]
    fn core_metric_ignores_model_scoped_and_expired_windows() {
        let claude = windowed(
            "a",
            &[
                ("five_hour", 40.0, Some(-1)),
                ("seven_day", 30.0, Some(48)),
                ("seven_day_opus", 99.0, Some(48)),
                ("weekly_scoped_0123456789abcdef", 97.0, Some(48)),
                ("seven_day_cowork", 95.0, Some(48)),
            ],
        );
        assert_eq!(limiting_id(&claude, TrayMetric::Core), Some("seven_day"));
        assert_eq!(
            limiting_id(&claude, TrayMetric::All),
            Some("seven_day_opus")
        );
        assert_eq!(limiting_id(&claude, TrayMetric::Weekly), Some("seven_day"));
        assert_eq!(
            limiting_id(&claude, TrayMetric::Session),
            Some("seven_day_opus")
        );

        let codex = windowed(
            "b",
            &[
                ("primary_window", 70.0, Some(2)),
                ("secondary_window", 20.0, Some(100)),
                ("extra_0123456789abcdef_primary_window", 90.0, Some(2)),
            ],
        );
        assert_eq!(
            limiting_id(&codex, TrayMetric::Core),
            Some("primary_window")
        );
        assert_eq!(
            limiting_id(&codex, TrayMetric::Session),
            Some("primary_window")
        );
        assert_eq!(
            limiting_id(&codex, TrayMetric::Weekly),
            Some("secondary_window")
        );
        assert_eq!(
            limiting_id(&codex, TrayMetric::All),
            Some("extra_0123456789abcdef_primary_window")
        );
    }

    #[test]
    fn core_metric_falls_back_to_any_window_without_core_windows() {
        let account = windowed(
            "a",
            &[
                ("seven_day_sonnet", 60.0, None),
                ("seven_day_opus", 80.0, None),
            ],
        );
        assert_eq!(
            limiting_id(&account, TrayMetric::Core),
            Some("seven_day_opus")
        );
        assert_eq!(limiting_id(&windowed("b", &[]), TrayMetric::Core), None);
    }

    #[test]
    fn lowest_account_uses_the_selected_metric() {
        let mut state = AppState {
            revision: 0,
            accounts: vec![
                windowed(
                    "a",
                    &[
                        ("five_hour", 20.0, Some(2)),
                        ("seven_day_opus", 99.0, Some(48)),
                    ],
                ),
                windowed(
                    "b",
                    &[("five_hour", 60.0, Some(2)), ("seven_day", 10.0, Some(48))],
                ),
            ],
            settings: Settings {
                tray_mode: TrayMode::Lowest,
                ..Settings::default()
            },
            refreshing: false,
            notice: None,
            recovery: false,
            recovered: Vec::new(),
            ignored_sources: Vec::new(),
            switching: Default::default(),
            notification_failed_at: None,
        };
        assert_eq!(
            selected(&state.accounts, &state.settings, time::now())
                .unwrap()
                .id,
            "b"
        );
        state.settings.tray_metric = TrayMetric::All;
        assert_eq!(
            selected(&state.accounts, &state.settings, time::now())
                .unwrap()
                .id,
            "a"
        );
        state.settings.tray_metric = TrayMetric::Weekly;
        assert_eq!(
            selected(&state.accounts, &state.settings, time::now())
                .unwrap()
                .id,
            "a"
        );
    }

    #[test]
    fn tooltip_names_the_followed_window_and_its_reset_time() {
        let now = time::now();
        let mut work = windowed("Personal", &[("seven_day", 58.0, Some(30))]);
        let reset = now + time::hours(30);
        let window = work.snapshot.as_ref().unwrap().windows[0].clone();
        assert_eq!(
            tooltip(Some(&work), Some(&window), false, now, Clock12h(false)),
            format!(
                "Margin · Personal · seven_day 42% remaining · resets {}",
                reset_clock(reset, now, Clock12h(false))
            )
        );
        let mut expired = window.clone();
        expired.resets_at = Some((now - time::mins(1)).to_rfc3339());
        assert_eq!(
            tooltip(Some(&work), Some(&expired), true, now, Clock12h(false)),
            "Margin · Personal · seven_day 42% remaining · last known"
        );
        work.snapshot = None;
        assert_eq!(
            tooltip(Some(&work), None, false, now, Clock12h(false)),
            "Margin · Personal · usage unavailable"
        );
        assert_eq!(
            tooltip(None, None, false, now, Clock12h(false)),
            "Margin · Add an account"
        );
    }

    fn expired_token() -> UsageError {
        UsageError {
            signed_out_since: Some("2026-10-16T10:00:00Z".into()),
            ..UsageError::new("signedOut", "Expired")
        }
    }

    fn read_ago(account: &mut Account, now: Timestamp, hours: i64) {
        if let Some(snapshot) = account.snapshot.as_mut() {
            snapshot.fetched_at = (now - time::hours(hours)).to_rfc3339();
        }
    }

    #[test]
    fn tooltip_names_an_idle_account_without_calling_it_signed_out() {
        let now = time::now();
        let clock = Clock12h(false);
        let mut idle = windowed("Work", &[("seven_day", 58.0, None)]);
        idle.error = Some(expired_token());
        read_ago(&mut idle, now, 3);
        let window = limiting_window(&idle, TrayMetric::Core, now)
            .unwrap()
            .clone();
        assert_eq!(
            tooltip(Some(&idle), Some(&window), true, now, clock),
            "Margin · Work · seven_day 42% remaining · idle, last read 3h ago"
        );
        idle.snapshot = None;
        assert_eq!(
            tooltip(Some(&idle), None, true, now, clock),
            "Margin · Work · idle, no reading yet"
        );
        let mut rejected = windowed("Work", &[("seven_day", 58.0, None)]);
        rejected.error = Some(UsageError::new("signedOut", "Rejected"));
        assert_eq!(idle_note(&rejected, now), None);
        assert_eq!(
            tooltip(Some(&rejected), Some(&window), true, now, clock),
            "Margin · Work · seven_day 42% remaining · last known"
        );
    }

    #[test]
    fn a_window_past_its_reset_is_never_the_current_value() {
        let now = time::now();
        let clock = Clock12h(false);
        let mut account = windowed(
            "Work",
            &[("five_hour", 90.0, Some(-1)), ("seven_day", 30.0, Some(48))],
        );
        read_ago(&mut account, now, 3);
        for metric in [TrayMetric::Core, TrayMetric::All, TrayMetric::Session] {
            assert_eq!(
                limiting_id(&account, metric),
                Some("seven_day"),
                "{metric:?}"
            );
        }
        let mut all_passed = windowed(
            "Work",
            &[
                ("five_hour", 90.0, Some(-1)),
                ("seven_day_opus", 95.0, Some(-1)),
            ],
        );
        read_ago(&mut all_passed, now, 3);
        for metric in [TrayMetric::Core, TrayMetric::All, TrayMetric::Weekly] {
            assert_eq!(limiting_id(&all_passed, metric), None, "{metric:?}");
        }
        let reset = now - time::hours(1);
        assert_eq!(
            tooltip(Some(&all_passed), None, true, now, clock),
            format!(
                "Margin · Work · five_hour reset {}, not read since",
                reset_clock(reset, now, clock)
            )
        );
        all_passed.error = Some(expired_token());
        assert!(tooltip(Some(&all_passed), None, true, now, clock)
            .ends_with("not read since · idle, last read 3h ago"));
    }

    #[test]
    fn an_account_past_its_reset_does_not_compete_for_the_tray() {
        let now = time::now();
        let mut passed = windowed("passed", &[("five_hour", 99.0, Some(-1))]);
        read_ago(&mut passed, now, 3);
        let current = windowed("current", &[("five_hour", 20.0, Some(2))]);
        let settings = Settings {
            tray_mode: TrayMode::Lowest,
            ..Settings::default()
        };
        let accounts = [passed, current];
        assert_eq!(selected(&accounts, &settings, now).unwrap().id, "current");
    }

    #[test]
    fn tooltip_marks_an_incomplete_reading() {
        let now = time::now();
        let mut account = windowed("Work", &[("seven_day", 58.0, None)]);
        account.snapshot.as_mut().unwrap().incomplete = true;
        let window = account.snapshot.as_ref().unwrap().windows[0].clone();
        assert_eq!(
            tooltip(Some(&account), Some(&window), false, now, Clock12h(false)),
            "Margin · Work · seven_day 42% remaining · incomplete"
        );
    }

    #[test]
    fn relative_ages_match_the_popover() {
        let now: Timestamp = "2026-10-16T12:00:00Z".parse().unwrap();
        for (at, age) in [
            ("2026-10-16T12:00:05Z", "just now"),
            ("2026-10-16T11:59:55Z", "just now"),
            ("2026-10-16T11:59:30Z", "30s ago"),
            ("2026-10-16T11:58:00Z", "2m ago"),
            ("2026-10-16T09:00:00Z", "3h ago"),
            ("2026-10-14T12:00:00Z", "2d ago"),
        ] {
            assert_eq!(relative_age(at, now).as_deref(), Some(age));
        }
        assert_eq!(relative_age("soon", now), None);
    }

    #[test]
    fn popover_shown_reports_time_since_last_hide() {
        let start = Instant::now();
        let mut seen = Seen::default();
        assert_eq!(seen.show(false, start), None);
        assert_eq!(seen.show(true, start), Some(0));
        seen.hidden_at = Some(start);
        assert_eq!(
            seen.show(false, start + std::time::Duration::from_millis(1500)),
            Some(1500)
        );
        assert_eq!(seen.show(true, start), Some(0));
    }

    #[test]
    fn identical_icon_inputs_reuse_the_last_render() {
        let mut cache = None;
        let key = IconKey::ring(36, Some(42.31), false, IconStyle::Template);
        let (first, rendered) = cached_icon(&mut cache, key.clone());
        assert!(rendered);
        let (again, rendered) = cached_icon(
            &mut cache,
            IconKey::ring(36, Some(42.34), false, IconStyle::Template),
        );
        assert!(!rendered);
        assert_eq!(first, again);
        let numbers = |readings: &[(Option<f64>, bool)], square| {
            IconKey::numbers(
                44,
                readings
                    .iter()
                    .map(|(amount, stale)| Reading::new(*amount, *stale))
                    .collect(),
                IconStyle::Template,
                square,
            )
        };
        for changed in [
            IconKey::ring(32, Some(42.3), false, IconStyle::Template),
            IconKey::ring(32, Some(42.3), true, IconStyle::Template),
            IconKey::ring(32, Some(42.3), true, IconStyle::DarkTaskbar),
            IconKey::ring(32, Some(12.0), true, IconStyle::DarkTaskbar),
            IconKey::ring(32, None, true, IconStyle::DarkTaskbar),
            numbers(&[(Some(42.3), false)], false),
            numbers(&[(Some(42.3), false), (Some(87.0), false)], false),
            numbers(&[(Some(42.3), false), (Some(87.0), true)], false),
            numbers(&[(Some(42.3), false)], true),
        ] {
            assert!(cached_icon(&mut cache, changed).1);
        }
        assert_eq!(
            key.render(),
            (36, ring_rgba(36, Some(42.3), false, IconStyle::Template))
        );
        let two = numbers(&[(Some(42.3), false), (None, false)], false);
        let (width, pixels) = two.render();
        assert_eq!(width, numeral::width(44, 2, false));
        assert_eq!(pixels.len(), (width * 44 * 4) as usize);
    }

    #[test]
    fn every_account_shows_each_one_in_order_only_where_there_is_room() {
        let now = time::now();
        let accounts: Vec<Account> = ["claude", "codex", "c", "d", "e"]
            .into_iter()
            .zip([58.0, 13.0, 40.0, 41.0, 42.0])
            .map(|(id, used)| account(id, &[used]))
            .collect();
        let ids = |settings: &Settings, wide| -> Vec<String> {
            shown(&accounts, settings, now, wide)
                .into_iter()
                .map(|account| account.id.clone())
                .collect()
        };
        let mut settings = Settings {
            tray_mode: TrayMode::All,
            ..Settings::default()
        };
        assert_eq!(ids(&settings, true), ["claude", "codex", "c", "d"]);
        assert_eq!(ids(&settings, false), ["claude"]);
        settings.tray_style = TrayStyle::Ring;
        assert_eq!(ids(&settings, true), ["claude"]);
        settings.tray_style = TrayStyle::Number;
        settings.tray_mode = TrayMode::Lowest;
        assert_eq!(ids(&settings, true), ["claude"]);
        settings.tray_mode = TrayMode::Pinned;
        settings.pinned_account_id = Some("codex".into());
        assert_eq!(ids(&settings, true), ["codex"]);
        assert!(shown(&[], &settings, now, true).is_empty());
    }

    #[test]
    fn the_icon_carries_one_reading_per_shown_account() {
        let now = time::now();
        let mut accounts = vec![account("claude", &[58.0]), account("codex", &[13.0])];
        accounts[1].error = Some(UsageError::new("network", "Offline"));
        let mut settings = Settings {
            tray_mode: TrayMode::All,
            ..Settings::default()
        };
        let both = shown(&accounts, &settings, now, true);
        let key = icon_key(44, &both, &settings, now, IconStyle::Template, true);
        assert_eq!(
            key,
            IconKey::numbers(
                44,
                vec![
                    Reading::new(Some(42.0), false),
                    Reading::new(Some(87.0), true)
                ],
                IconStyle::Template,
                false
            )
        );
        assert_eq!(
            summary_tooltip(&both, &settings, now),
            "Margin · claude 42% · codex 87% last known · remaining"
        );
        accounts[1].snapshot = None;
        let both = shown(&accounts, &settings, now, true);
        assert_eq!(
            summary_tooltip(&both, &settings, now),
            "Margin · claude 42% · codex unavailable · remaining"
        );
        settings.tray_style = TrayStyle::Ring;
        let one = shown(&accounts, &settings, now, true);
        assert_eq!(
            icon_key(36, &one, &settings, now, IconStyle::Template, true),
            IconKey::ring(36, Some(42.0), false, IconStyle::Template)
        );
        assert_eq!(
            icon_key(
                44,
                &[],
                &Settings::default(),
                now,
                IconStyle::Template,
                true
            ),
            IconKey::numbers(44, Vec::new(), IconStyle::Template, false)
        );
    }

    #[test]
    fn cocoa_coordinates_keep_content_size_across_retina_and_external_screens() {
        for (work, tray, expected_x, expected_y) in [
            (
                Bounds {
                    x: 0.0,
                    y: 0.0,
                    width: 1440.0,
                    height: 875.0,
                },
                Bounds {
                    x: 1368.0,
                    y: 875.0,
                    width: 24.0,
                    height: 25.0,
                },
                1020.0,
                215.0,
            ),
            (
                Bounds {
                    x: 1440.0,
                    y: -180.0,
                    width: 1920.0,
                    height: 1055.0,
                },
                Bounds {
                    x: 3288.0,
                    y: 875.0,
                    width: 24.0,
                    height: 25.0,
                },
                2940.0,
                215.0,
            ),
            (
                Bounds {
                    x: -1920.0,
                    y: -180.0,
                    width: 1920.0,
                    height: 1055.0,
                },
                Bounds {
                    x: -1872.0,
                    y: 875.0,
                    width: 24.0,
                    height: 25.0,
                },
                -1920.0,
                215.0,
            ),
            (
                Bounds {
                    x: 0.0,
                    y: 900.0,
                    width: 1920.0,
                    height: 1055.0,
                },
                Bounds {
                    x: 1848.0,
                    y: 1955.0,
                    width: 24.0,
                    height: 25.0,
                },
                1500.0,
                1295.0,
            ),
        ] {
            let placed = cocoa_layout(work, Some(tray), POPOVER_HEIGHT);
            assert_eq!(placed.frame.width, 420.0);
            assert_eq!(placed.frame.height, 660.0);
            assert_eq!(placed.frame.x, expected_x);
            assert_eq!(placed.frame.y, expected_y);
            assert_eq!(placed.frame.y + placed.frame.height, tray.y);
            assert_eq!(
                placed.frame.x + placed.arrow_x.unwrap(),
                tray.x + tray.width / 2.0
            );
        }
    }

    #[test]
    fn cocoa_small_work_area_and_missing_tray_stay_within_screen() {
        let work = Bounds {
            x: -360.0,
            y: 900.0,
            width: 360.0,
            height: 440.0,
        };
        let placed = cocoa_layout(work, None, POPOVER_HEIGHT);
        assert_eq!(placed.frame.x, work.x);
        assert_eq!(placed.frame.y, work.y);
        assert_eq!(placed.frame.width, work.width);
        assert_eq!(placed.frame.height, work.height);
        assert_eq!(placed.arrow_x, None);
    }

    #[test]
    fn retina_arrow_tracks_tray_after_right_edge_clamping() {
        let work = Bounds {
            x: 0.0,
            y: 50.0,
            width: 2880.0,
            height: 1750.0,
        };
        let tray = Bounds {
            x: 2736.0,
            y: 0.0,
            width: 48.0,
            height: 50.0,
        };
        let placed = layout(work, Some(tray), 2.0, true, POPOVER_HEIGHT);
        assert_eq!(placed.frame.x, 2040.0);
        assert_eq!(placed.frame.y, 50.0);
        assert_eq!(placed.arrow_x, Some(360.0));
        assert_eq!(placed.frame.x + placed.arrow_x.unwrap() * 2.0, 2760.0);
    }

    #[test]
    fn left_monitor_coordinates_keep_arrow_aligned() {
        let work = Bounds {
            x: -1920.0,
            y: 25.0,
            width: 1920.0,
            height: 1055.0,
        };
        let tray = Bounds {
            x: -1872.0,
            y: 0.0,
            width: 24.0,
            height: 25.0,
        };
        let placed = layout(work, Some(tray), 1.0, true, POPOVER_HEIGHT);
        assert_eq!(placed.frame.x, -1920.0);
        assert_eq!(placed.arrow_x, Some(60.0));
    }

    #[test]
    fn unavailable_or_outside_anchor_has_no_misleading_arrow() {
        let work = Bounds {
            x: 0.0,
            y: 25.0,
            width: 1280.0,
            height: 775.0,
        };
        let centered = layout(work, None, 1.0, true, POPOVER_HEIGHT);
        assert_eq!(centered.frame.x, 430.0);
        assert_eq!(centered.arrow_x, None);
        let hidden = Bounds {
            x: 0.0,
            y: 800.0,
            width: 34.0,
            height: 0.0,
        };
        let fallback = layout(work, Some(hidden), 1.0, true, POPOVER_HEIGHT);
        assert_eq!(fallback.frame.x, centered.frame.x);
        assert_eq!(fallback.frame.y, centered.frame.y);
        assert_eq!(fallback.arrow_x, None);
        let edge = Bounds {
            x: 1260.0,
            y: 0.0,
            width: 20.0,
            height: 25.0,
        };
        assert_eq!(
            layout(work, Some(edge), 1.0, true, POPOVER_HEIGHT).arrow_x,
            None
        );
    }

    #[test]
    fn popover_height_follows_content_within_bounds() {
        assert_eq!(popover_height(None), POPOVER_HEIGHT);
        assert_eq!(popover_height(Some(f64::NAN)), POPOVER_HEIGHT);
        assert_eq!(popover_height(Some(311.2)), 312.0);
        assert_eq!(popover_height(Some(40.0)), POPOVER_MIN_HEIGHT);
        assert_eq!(popover_height(Some(2000.0)), POPOVER_HEIGHT);
    }

    #[test]
    fn short_popover_stays_attached_to_the_tray() {
        let work = Bounds {
            x: 0.0,
            y: 0.0,
            width: 1440.0,
            height: 875.0,
        };
        let tray = Bounds {
            x: 1368.0,
            y: 875.0,
            width: 24.0,
            height: 25.0,
        };
        let placed = cocoa_layout(work, Some(tray), 300.0);
        assert_eq!(placed.frame.height, 300.0);
        assert_eq!(placed.frame.y + placed.frame.height, tray.y);
        let work = Bounds {
            x: 0.0,
            y: 0.0,
            width: 1920.0 * 1.5,
            height: 1040.0 * 1.5,
        };
        let tray = Bounds {
            x: 1800.0 * 1.5,
            y: 1040.0 * 1.5,
            width: 24.0 * 1.5,
            height: 40.0 * 1.5,
        };
        let placed = layout(work, Some(tray), 1.5, false, 300.0);
        assert_eq!(placed.frame.height, 450.0);
        assert_eq!(placed.frame.y + placed.frame.height, tray.y);
    }

    #[test]
    fn windows_taskbar_placement_respects_each_scale() {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let work = Bounds {
                x: -1920.0 * scale,
                y: 0.0,
                width: 1920.0 * scale,
                height: 1040.0 * scale,
            };
            let tray = Bounds {
                x: -80.0 * scale,
                y: 1040.0 * scale,
                width: 24.0 * scale,
                height: 40.0 * scale,
            };
            let placed = layout(work, Some(tray), scale, false, POPOVER_HEIGHT);
            assert_eq!(placed.frame.width, 420.0 * scale);
            assert_eq!(placed.frame.height, 660.0 * scale);
            assert_eq!(placed.frame.x + placed.frame.width, 0.0);
            assert_eq!(placed.frame.y + placed.frame.height, tray.y);
            assert_eq!(placed.arrow_x, None);
        }
    }

    #[test]
    fn top_taskbar_places_window_below_and_small_displays_fit() {
        let work = Bounds {
            x: 0.0,
            y: 40.0,
            width: 360.0,
            height: 440.0,
        };
        let tray = Bounds {
            x: 300.0,
            y: 0.0,
            width: 24.0,
            height: 40.0,
        };
        let placed = layout(work, Some(tray), 1.5, false, POPOVER_HEIGHT);
        assert_eq!(placed.frame.x, 0.0);
        assert_eq!(placed.frame.y, 40.0);
        assert_eq!(placed.frame.width, 360.0);
        assert_eq!(placed.frame.height, 440.0);
    }
}
