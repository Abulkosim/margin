pub mod accounts;
pub mod autostart;
pub mod burn;
pub mod delivery;
pub mod digest;
pub mod digits;
pub mod forecast;
pub mod fsutil;
pub mod history;
pub mod install;
pub mod model;
pub mod notifications;
pub mod numeral;
pub mod outage;
pub mod poller;
pub mod providers;
pub mod report;
pub mod ring;
#[cfg(any(target_os = "macos", test))]
pub mod security;
pub mod settings;
pub mod store;
pub mod switch;
pub mod time;
pub mod tray;

#[cfg(test)]
pub(crate) mod time_golden;

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
