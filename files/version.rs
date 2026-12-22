//! Static build info for Soundtoys Devil Loc Deluxe.

pub const BUILD_VERSION: &str  = "v3.3.19";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "8eb7c710ba12";
pub const BUILD_TIMESTAMP: u64 = 1750145262;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Soundtoys Devil Loc Deluxe", BUILD_VERSION, BUILD_CHANNEL)
}
