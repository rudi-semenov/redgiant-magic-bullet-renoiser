//! Static build info for Redgiant Magic Bullet Renoiser.

pub const BUILD_VERSION: &str  = "v3.9.4";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "b2f922fe3615";
pub const BUILD_TIMESTAMP: u64 = 1749903261;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Redgiant Magic Bullet Renoiser", BUILD_VERSION, BUILD_CHANNEL)
}
