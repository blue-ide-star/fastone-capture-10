//! Static build info for Fastone Capture 10.

pub const BUILD_VERSION: &str  = "v2.4.21";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "8d40c9e7eefd";
pub const BUILD_TIMESTAMP: u64 = 1754392526;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Fastone Capture 10", BUILD_VERSION, BUILD_CHANNEL)
}
