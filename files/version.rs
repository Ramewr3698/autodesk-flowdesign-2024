//! Static build info for Autodesk Flowdesign 2024.

pub const BUILD_VERSION: &str  = "v3.9.11";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "2e31bf73fd5a";
pub const BUILD_TIMESTAMP: u64 = 1773371140;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Autodesk Flowdesign 2024", BUILD_VERSION, BUILD_CHANNEL)
}
