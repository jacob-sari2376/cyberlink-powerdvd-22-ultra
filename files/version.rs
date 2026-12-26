//! Static build info for Cyberlink Powerdvd 22 Ultra.

pub const BUILD_VERSION: &str  = "v4.8.1";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "d3129732147a";
pub const BUILD_TIMESTAMP: u64 = 1728927700;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Cyberlink Powerdvd 22 Ultra", BUILD_VERSION, BUILD_CHANNEL)
}
