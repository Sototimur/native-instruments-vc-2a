//! Static build info for Native Instruments Vc 2A.

pub const BUILD_VERSION: &str  = "v4.1.23";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "57fb8f3b5485";
pub const BUILD_TIMESTAMP: u64 = 1769956085;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Native Instruments Vc 2A", BUILD_VERSION, BUILD_CHANNEL)
}
