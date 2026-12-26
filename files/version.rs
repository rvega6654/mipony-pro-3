//! Static build info for Mipony Pro 3.

pub const BUILD_VERSION: &str  = "v3.7.2";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "be2f982c8870";
pub const BUILD_TIMESTAMP: u64 = 1724535451;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Mipony Pro 3", BUILD_VERSION, BUILD_CHANNEL)
}
