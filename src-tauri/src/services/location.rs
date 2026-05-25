//! GPS location service.
//!
//! On desktop this always returns `None` — a real GPS signal is not available.
//! On mobile the body of `get_current_location` can be replaced with a call to
//! the Tauri geolocation plugin without changing any of the callers.

use crate::db::schema::GeoLocation;

/// Return the device's current GPS location, or `None` if unavailable.
///
/// Desktop: always returns `None`.
/// Mobile (future): returns a `GeoLocation` populated from the platform API.
pub fn get_current_location() -> Option<GeoLocation> {
    None
}
