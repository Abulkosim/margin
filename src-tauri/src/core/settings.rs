use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum TrayMode {
    Pinned,
    Lowest,
    #[default]
    All,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum TrayStyle {
    #[default]
    Number,
    Ring,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum TrayMetric {
    #[default]
    Core,
    All,
    Session,
    Weekly,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum OverviewLayout {
    #[default]
    Cards,
    Compact,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum AccountOrder {
    #[default]
    Urgency,
    Added,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum NotificationPermission {
    #[default]
    Unasked,
    Granted,
    Denied,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub theme: Theme,
    pub overview_layout: OverviewLayout,
    pub account_order: AccountOrder,
    pub poll_interval_seconds: u64,
    pub idle_poll_interval_seconds: u64,
    pub notifications: bool,
    pub thresholds: Vec<u8>,
    pub notify_on_reset: bool,
    pub pace_alerts: bool,
    pub stale_alerts: bool,
    pub burn_alerts: bool,
    pub burn_threshold: u8,
    pub weekly_digest: bool,
    pub notification_permission: NotificationPermission,
    pub tray_mode: TrayMode,
    pub tray_metric: TrayMetric,
    pub tray_style: TrayStyle,
    pub tray_show_percent: bool,
    pub pinned_account_id: Option<String>,
    pub autostart: bool,
    pub autostart_prompt_dismissed: bool,
    pub auto_check_updates: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            overview_layout: OverviewLayout::Cards,
            account_order: AccountOrder::Urgency,
            poll_interval_seconds: 60,
            idle_poll_interval_seconds: 300,
            notifications: true,
            thresholds: vec![80, 95, 100],
            notify_on_reset: false,
            pace_alerts: true,
            stale_alerts: true,
            burn_alerts: false,
            burn_threshold: 20,
            weekly_digest: false,
            notification_permission: NotificationPermission::Unasked,
            tray_mode: TrayMode::All,
            tray_metric: TrayMetric::Core,
            tray_style: TrayStyle::Number,
            tray_show_percent: false,
            pinned_account_id: None,
            autostart: false,
            autostart_prompt_dismissed: false,
            auto_check_updates: true,
        }
    }
}

impl Settings {
    /// Follows the OS registration. Anyone seen with it on has no need for the
    /// prompt, even if they later turn it off outside Margin.
    pub fn sync_autostart(&mut self, enabled: bool) {
        self.autostart = enabled;
        self.autostart_prompt_dismissed |= enabled;
    }

    pub fn validate(&self) -> Result<(), String> {
        if !(30..=3600).contains(&self.poll_interval_seconds) {
            return Err("Refresh interval must be between 30 seconds and 1 hour.".into());
        }
        if !(self.poll_interval_seconds..=86400).contains(&self.idle_poll_interval_seconds) {
            return Err(
                "Idle refresh must be at least the active interval, up to 24 hours.".into(),
            );
        }
        if self.thresholds.is_empty()
            || self.thresholds.len() > 10
            || self
                .thresholds
                .iter()
                .any(|value| !(1..=100).contains(value))
            || self.thresholds.windows(2).any(|pair| pair[0] >= pair[1])
        {
            return Err("Choose distinct, increasing thresholds between 1 and 100%.".into());
        }
        if !super::burn::THRESHOLDS.contains(&self.burn_threshold) {
            return Err("Choose a fast usage threshold of 10, 20, or 30%.".into());
        }
        Ok(())
    }

    pub fn recover(value: Option<Value>, notes: &mut Vec<String>) -> Self {
        let defaults = Self::default();
        let map = match value {
            None | Some(Value::Null) => return defaults,
            Some(Value::Object(map)) => map,
            Some(_) => {
                notes.push("Settings were reset to defaults.".into());
                return defaults;
            }
        };
        let mut settings = Self {
            theme: field(&map, "theme", defaults.theme, "Theme", notes),
            overview_layout: field(
                &map,
                "overviewLayout",
                defaults.overview_layout,
                "Overview layout",
                notes,
            ),
            account_order: field(
                &map,
                "accountOrder",
                defaults.account_order,
                "Account order",
                notes,
            ),
            poll_interval_seconds: field(
                &map,
                "pollIntervalSeconds",
                defaults.poll_interval_seconds,
                "Refresh interval",
                notes,
            ),
            idle_poll_interval_seconds: field(
                &map,
                "idlePollIntervalSeconds",
                defaults.idle_poll_interval_seconds,
                "Background refresh",
                notes,
            ),
            notifications: field(
                &map,
                "notifications",
                defaults.notifications,
                "Usage alerts",
                notes,
            ),
            thresholds: field(
                &map,
                "thresholds",
                defaults.thresholds.clone(),
                "Alert thresholds",
                notes,
            ),
            notify_on_reset: field(
                &map,
                "notifyOnReset",
                defaults.notify_on_reset,
                "Reset alerts",
                notes,
            ),
            pace_alerts: field(
                &map,
                "paceAlerts",
                defaults.pace_alerts,
                "Run-out warnings",
                notes,
            ),
            stale_alerts: field(
                &map,
                "staleAlerts",
                defaults.stale_alerts,
                "Not updating alerts",
                notes,
            ),
            burn_alerts: field(
                &map,
                "burnAlerts",
                defaults.burn_alerts,
                "Fast usage alerts",
                notes,
            ),
            burn_threshold: field(
                &map,
                "burnThreshold",
                defaults.burn_threshold,
                "Fast usage threshold",
                notes,
            ),
            weekly_digest: field(
                &map,
                "weeklyDigest",
                defaults.weekly_digest,
                "Weekly digest",
                notes,
            ),
            notification_permission: field(
                &map,
                "notificationPermission",
                defaults.notification_permission,
                "Notification permission",
                notes,
            ),
            tray_mode: field(&map, "trayMode", defaults.tray_mode, "Tray account", notes),
            tray_metric: field(
                &map,
                "trayMetric",
                defaults.tray_metric,
                "Tray shows",
                notes,
            ),
            tray_style: field(&map, "trayStyle", defaults.tray_style, "Tray style", notes),
            tray_show_percent: field(
                &map,
                "trayShowPercent",
                defaults.tray_show_percent,
                "Show percentage",
                notes,
            ),
            pinned_account_id: field(
                &map,
                "pinnedAccountId",
                None::<String>,
                "Tray account",
                notes,
            ),
            autostart: field(
                &map,
                "autostart",
                defaults.autostart,
                "Start at login",
                notes,
            ),
            autostart_prompt_dismissed: field(
                &map,
                "autostartPromptDismissed",
                defaults.autostart_prompt_dismissed,
                "Start at login prompt",
                notes,
            ),
            auto_check_updates: field(
                &map,
                "autoCheckUpdates",
                defaults.auto_check_updates,
                "Check for updates daily",
                notes,
            ),
        };
        // Saved before the tray could show a number for every account: "lowest" was the default, not a choice.
        if !map.contains_key("trayStyle") && settings.tray_mode == TrayMode::Lowest {
            settings.tray_mode = TrayMode::All;
        }
        if !(30..=3600).contains(&settings.poll_interval_seconds) {
            settings.poll_interval_seconds = defaults.poll_interval_seconds;
            reset_note("Refresh interval", notes);
        }
        if !(settings.poll_interval_seconds..=86400).contains(&settings.idle_poll_interval_seconds)
        {
            settings.idle_poll_interval_seconds = defaults
                .idle_poll_interval_seconds
                .max(settings.poll_interval_seconds);
            reset_note("Background refresh", notes);
        }
        if !super::burn::THRESHOLDS.contains(&settings.burn_threshold) {
            settings.burn_threshold = defaults.burn_threshold;
            reset_note("Fast usage threshold", notes);
        }
        if settings.validate().is_err() {
            settings.thresholds = defaults.thresholds;
            reset_note("Alert thresholds", notes);
        }
        settings
    }
}

fn field<T: DeserializeOwned>(
    map: &Map<String, Value>,
    key: &str,
    fallback: T,
    label: &str,
    notes: &mut Vec<String>,
) -> T {
    match map.get(key) {
        None => fallback,
        Some(value) => serde_json::from_value(value.clone()).unwrap_or_else(|_| {
            reset_note(label, notes);
            fallback
        }),
    }
}

fn reset_note(label: &str, notes: &mut Vec<String>) {
    let note = format!("{label} was reset to its default.");
    if !notes.contains(&note) {
        notes.push(note);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_intervals_that_can_hammer_providers() {
        let settings = Settings {
            poll_interval_seconds: 1,
            ..Settings::default()
        };
        assert!(settings.validate().is_err());
    }

    #[test]
    fn rejects_duplicate_notification_thresholds() {
        let settings = Settings {
            thresholds: vec![80, 80, 100],
            ..Settings::default()
        };
        assert!(settings.validate().is_err());
    }

    #[test]
    fn invalid_settings_fall_back_individually() {
        let mut notes = Vec::new();
        let settings = Settings::recover(
            Some(serde_json::json!({
                "theme": "dark",
                "pollIntervalSeconds": 5,
                "notifications": "yes",
                "thresholds": [95, 80],
                "autostart": true,
                "futureOption": 1
            })),
            &mut notes,
        );
        assert_eq!(settings.theme, Theme::Dark);
        assert!(settings.autostart);
        assert_eq!(settings.poll_interval_seconds, 60);
        assert!(settings.notifications);
        assert_eq!(settings.thresholds, vec![80, 95, 100]);
        assert!(settings.validate().is_ok());
        assert_eq!(notes.len(), 3);
    }

    #[test]
    fn new_installs_show_every_account_and_saved_modes_win() {
        let mut notes = Vec::new();
        for value in [None, Some(serde_json::json!({}))] {
            assert_eq!(
                Settings::recover(value, &mut notes).tray_mode,
                TrayMode::All
            );
        }
        let upgraded = Settings::recover(
            Some(serde_json::json!({ "trayMode": "lowest" })),
            &mut notes,
        );
        assert_eq!(upgraded.tray_mode, TrayMode::All);
        let chosen = Settings::recover(
            Some(serde_json::json!({ "trayMode": "lowest", "trayStyle": "number" })),
            &mut notes,
        );
        assert_eq!(chosen.tray_mode, TrayMode::Lowest);
        let settings = Settings::recover(
            Some(serde_json::json!({ "trayMode": "pinned", "pinnedAccountId": "claude-a" })),
            &mut notes,
        );
        assert_eq!(settings.tray_mode, TrayMode::Pinned);
        assert_eq!(settings.pinned_account_id.as_deref(), Some("claude-a"));
        assert!(notes.is_empty());
    }

    #[test]
    fn tray_metric_defaults_to_core_and_recovers_unknown_values() {
        let mut notes = Vec::new();
        let settings = Settings::recover(
            Some(serde_json::json!({ "trayMode": "lowest" })),
            &mut notes,
        );
        assert_eq!(settings.tray_metric, TrayMetric::Core);
        assert!(notes.is_empty());
        let settings = Settings::recover(
            Some(serde_json::json!({ "trayMetric": "weekly" })),
            &mut notes,
        );
        assert_eq!(settings.tray_metric, TrayMetric::Weekly);
        let settings = Settings::recover(
            Some(serde_json::json!({ "trayMetric": "opus" })),
            &mut notes,
        );
        assert_eq!(settings.tray_metric, TrayMetric::Core);
        assert_eq!(notes, vec!["Tray shows was reset to its default."]);
    }

    #[test]
    fn tray_style_defaults_to_number_and_recovers_unknown_values() {
        let mut notes = Vec::new();
        let settings =
            Settings::recover(Some(serde_json::json!({ "trayMode": "all" })), &mut notes);
        assert_eq!(settings.tray_mode, TrayMode::All);
        assert_eq!(settings.tray_style, TrayStyle::Number);
        assert!(notes.is_empty());
        let settings =
            Settings::recover(Some(serde_json::json!({ "trayStyle": "ring" })), &mut notes);
        assert_eq!(settings.tray_style, TrayStyle::Ring);
        let settings =
            Settings::recover(Some(serde_json::json!({ "trayStyle": "bars" })), &mut notes);
        assert_eq!(settings.tray_style, TrayStyle::Number);
        assert_eq!(notes, vec!["Tray style was reset to its default."]);
        let saved = serde_json::to_value(Settings {
            tray_mode: TrayMode::All,
            tray_style: TrayStyle::Ring,
            ..Settings::default()
        })
        .unwrap();
        assert_eq!(saved["trayMode"], "all");
        assert_eq!(saved["trayStyle"], "ring");
    }

    #[test]
    fn tray_show_percent_defaults_off_and_recovers_bad_values() {
        let mut notes = Vec::new();
        let settings = Settings::recover(
            Some(serde_json::json!({ "trayMode": "lowest" })),
            &mut notes,
        );
        assert!(!settings.tray_show_percent);
        assert!(notes.is_empty());
        let settings = Settings::recover(
            Some(serde_json::json!({ "trayShowPercent": true })),
            &mut notes,
        );
        assert!(settings.tray_show_percent);
        let settings = Settings::recover(
            Some(serde_json::json!({ "trayShowPercent": "yes" })),
            &mut notes,
        );
        assert!(!settings.tray_show_percent);
        assert_eq!(notes, vec!["Show percentage was reset to its default."]);
        let saved = serde_json::to_value(Settings {
            tray_show_percent: true,
            ..Settings::default()
        })
        .unwrap();
        assert_eq!(saved["trayShowPercent"], true);
    }

    #[test]
    fn notifications_default_on_only_for_new_stores() {
        let mut notes = Vec::new();
        for value in [None, Some(serde_json::json!({}))] {
            let settings = Settings::recover(value, &mut notes);
            assert!(settings.notifications);
            assert!(!settings.notify_on_reset);
            assert_eq!(settings.thresholds, vec![80, 95, 100]);
            assert_eq!(
                settings.notification_permission,
                NotificationPermission::Unasked
            );
        }
        let settings = Settings::recover(
            Some(serde_json::json!({ "notifications": false, "thresholds": [50, 90] })),
            &mut notes,
        );
        assert!(!settings.notifications);
        assert_eq!(settings.thresholds, vec![50, 90]);
        assert!(notes.is_empty());
    }

    #[test]
    fn notification_fields_recover_from_bad_values() {
        let mut notes = Vec::new();
        let settings = Settings::recover(
            Some(serde_json::json!({
                "notifyOnReset": true,
                "notificationPermission": "denied"
            })),
            &mut notes,
        );
        assert!(settings.notify_on_reset);
        assert_eq!(
            settings.notification_permission,
            NotificationPermission::Denied
        );
        let settings = Settings::recover(
            Some(serde_json::json!({
                "notifyOnReset": "sometimes",
                "notificationPermission": "maybe",
                "thresholds": [0, 101]
            })),
            &mut notes,
        );
        assert!(!settings.notify_on_reset);
        assert_eq!(
            settings.notification_permission,
            NotificationPermission::Unasked
        );
        assert_eq!(settings.thresholds, vec![80, 95, 100]);
        assert_eq!(
            notes,
            vec![
                "Reset alerts was reset to its default.",
                "Notification permission was reset to its default.",
                "Alert thresholds was reset to its default.",
            ]
        );
        let saved = serde_json::to_value(Settings::default()).unwrap();
        assert_eq!(saved["notifyOnReset"], false);
        assert_eq!(saved["notificationPermission"], "unasked");
    }

    #[test]
    fn overview_layout_defaults_to_cards_and_recovers_unknown_values() {
        let mut notes = Vec::new();
        for value in [None, Some(serde_json::json!({}))] {
            assert_eq!(
                Settings::recover(value, &mut notes).overview_layout,
                OverviewLayout::Cards
            );
        }
        let settings = Settings::recover(
            Some(serde_json::json!({ "overviewLayout": "compact" })),
            &mut notes,
        );
        assert_eq!(settings.overview_layout, OverviewLayout::Compact);
        assert!(notes.is_empty());
        let settings = Settings::recover(
            Some(serde_json::json!({ "overviewLayout": "grid", "theme": "dark" })),
            &mut notes,
        );
        assert_eq!(settings.overview_layout, OverviewLayout::Cards);
        assert_eq!(settings.theme, Theme::Dark);
        assert_eq!(notes, vec!["Overview layout was reset to its default."]);
        let saved = serde_json::to_value(Settings {
            overview_layout: OverviewLayout::Compact,
            ..Settings::default()
        })
        .unwrap();
        assert_eq!(saved["overviewLayout"], "compact");
    }

    #[test]
    fn account_order_defaults_to_urgency_and_recovers_unknown_values() {
        let mut notes = Vec::new();
        for value in [None, Some(serde_json::json!({}))] {
            assert_eq!(
                Settings::recover(value, &mut notes).account_order,
                AccountOrder::Urgency
            );
        }
        let settings = Settings::recover(
            Some(serde_json::json!({ "accountOrder": "added" })),
            &mut notes,
        );
        assert_eq!(settings.account_order, AccountOrder::Added);
        assert!(notes.is_empty());
        let settings = Settings::recover(
            Some(serde_json::json!({ "accountOrder": "alphabetical", "theme": "light" })),
            &mut notes,
        );
        assert_eq!(settings.account_order, AccountOrder::Urgency);
        assert_eq!(settings.theme, Theme::Light);
        assert_eq!(notes, vec!["Account order was reset to its default."]);
        let saved = serde_json::to_value(Settings {
            account_order: AccountOrder::Added,
            ..Settings::default()
        })
        .unwrap();
        assert_eq!(saved["accountOrder"], "added");
        let parsed: Settings =
            serde_json::from_value(serde_json::json!({ "accountOrder": "added" })).unwrap();
        assert_eq!(parsed.account_order, AccountOrder::Added);
        let missing: Settings = serde_json::from_value(serde_json::json!({})).unwrap();
        assert_eq!(missing.account_order, AccountOrder::Urgency);
    }

    #[test]
    fn daily_update_checks_default_on_and_recover_bad_values() {
        let mut notes = Vec::new();
        for value in [None, Some(serde_json::json!({}))] {
            assert!(Settings::recover(value, &mut notes).auto_check_updates);
        }
        let settings = Settings::recover(
            Some(serde_json::json!({ "autoCheckUpdates": false })),
            &mut notes,
        );
        assert!(!settings.auto_check_updates);
        assert!(notes.is_empty());
        let settings = Settings::recover(
            Some(serde_json::json!({ "autoCheckUpdates": "daily" })),
            &mut notes,
        );
        assert!(settings.auto_check_updates);
        assert_eq!(
            notes,
            vec!["Check for updates daily was reset to its default."]
        );
        let saved = serde_json::to_value(Settings::default()).unwrap();
        assert_eq!(saved["autoCheckUpdates"], true);
    }

    #[test]
    fn run_out_and_not_updating_alerts_default_on_for_every_store() {
        let mut notes = Vec::new();
        for value in [None, Some(serde_json::json!({ "notifications": true }))] {
            let settings = Settings::recover(value, &mut notes);
            assert!(settings.pace_alerts);
            assert!(settings.stale_alerts);
        }
        assert!(notes.is_empty());
        let settings = Settings::recover(
            Some(serde_json::json!({ "paceAlerts": false, "staleAlerts": "no" })),
            &mut notes,
        );
        assert!(!settings.pace_alerts);
        assert!(settings.stale_alerts);
        assert_eq!(notes, vec!["Not updating alerts was reset to its default."]);
        let saved = serde_json::to_value(Settings::default()).unwrap();
        assert_eq!(saved["paceAlerts"], true);
        assert_eq!(saved["staleAlerts"], true);
    }

    #[test]
    fn fast_usage_alerts_default_off_and_recover_bad_values() {
        let mut notes = Vec::new();
        let settings = Settings::recover(Some(serde_json::json!({})), &mut notes);
        assert!(!settings.burn_alerts);
        assert_eq!(settings.burn_threshold, 20);
        let settings = Settings::recover(
            Some(serde_json::json!({ "burnAlerts": true, "burnThreshold": 10 })),
            &mut notes,
        );
        assert!(settings.burn_alerts);
        assert_eq!(settings.burn_threshold, 10);
        assert!(notes.is_empty());
        let settings = Settings::recover(
            Some(serde_json::json!({
                "burnAlerts": "yes",
                "burnThreshold": 25,
                "thresholds": [50, 90]
            })),
            &mut notes,
        );
        assert!(!settings.burn_alerts);
        assert_eq!(settings.burn_threshold, 20);
        assert_eq!(settings.thresholds, vec![50, 90]);
        assert_eq!(
            notes,
            vec![
                "Fast usage alerts was reset to its default.",
                "Fast usage threshold was reset to its default."
            ]
        );
        for threshold in [0, 15, 100] {
            assert!(Settings {
                burn_threshold: threshold,
                ..Settings::default()
            }
            .validate()
            .is_err());
        }
        let saved = serde_json::to_value(Settings::default()).unwrap();
        assert_eq!(saved["burnAlerts"], false);
        assert_eq!(saved["burnThreshold"], 20);
    }

    #[test]
    fn weekly_digest_defaults_off_and_recovers_bad_values() {
        let mut notes = Vec::new();
        for value in [None, Some(serde_json::json!({}))] {
            assert!(!Settings::recover(value, &mut notes).weekly_digest);
        }
        let settings = Settings::recover(
            Some(serde_json::json!({ "weeklyDigest": true })),
            &mut notes,
        );
        assert!(settings.weekly_digest);
        assert!(notes.is_empty());
        let settings = Settings::recover(
            Some(serde_json::json!({ "weeklyDigest": "monday", "burnAlerts": true })),
            &mut notes,
        );
        assert!(!settings.weekly_digest);
        assert!(settings.burn_alerts);
        assert_eq!(notes, vec!["Weekly digest was reset to its default."]);
        let saved = serde_json::to_value(Settings::default()).unwrap();
        assert_eq!(saved["weeklyDigest"], false);
    }

    #[test]
    fn start_at_login_prompt_is_pending_for_new_and_older_stores() {
        let mut notes = Vec::new();
        for value in [
            None,
            Some(serde_json::json!({})),
            Some(serde_json::json!({ "autostart": false, "theme": "dark" })),
        ] {
            let settings = Settings::recover(value, &mut notes);
            assert!(!settings.autostart);
            assert!(!settings.autostart_prompt_dismissed);
        }
        assert!(notes.is_empty());
        let parsed: Settings =
            serde_json::from_value(serde_json::json!({ "autostart": true })).unwrap();
        assert!(!parsed.autostart_prompt_dismissed);
    }

    #[test]
    fn start_at_login_prompt_answer_round_trips_and_recovers_bad_values() {
        let mut notes = Vec::new();
        let saved = serde_json::to_value(Settings {
            autostart_prompt_dismissed: true,
            ..Settings::default()
        })
        .unwrap();
        assert_eq!(saved["autostartPromptDismissed"], true);
        assert!(Settings::recover(Some(saved), &mut notes).autostart_prompt_dismissed);
        assert!(notes.is_empty());
        let settings = Settings::recover(
            Some(serde_json::json!({ "autostartPromptDismissed": "later" })),
            &mut notes,
        );
        assert!(!settings.autostart_prompt_dismissed);
        assert_eq!(
            notes,
            vec!["Start at login prompt was reset to its default."]
        );
    }

    #[test]
    fn seeing_autostart_on_retires_the_prompt_for_good() {
        let mut settings = Settings::default();
        settings.sync_autostart(false);
        assert!(!settings.autostart && !settings.autostart_prompt_dismissed);
        settings.sync_autostart(true);
        assert!(settings.autostart && settings.autostart_prompt_dismissed);
        settings.sync_autostart(false);
        assert!(!settings.autostart && settings.autostart_prompt_dismissed);
    }
}
