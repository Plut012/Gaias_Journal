//! Camera / photo storage service.
//!
//! Desktop approach: the caller obtains a source file path via a frontend
//! file-picker dialog, then passes it here to be copied into the app data
//! directory.  On mobile this function can be swapped for a proper camera
//! plugin call without touching the rest of the codebase.

use crate::db::schema::PhotoData;
use chrono::Utc;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CameraError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid source path: {0}")]
    InvalidPath(String),
}

/// Copy a photo from `source_path` into `{app_data_dir}/photos/` and return
/// metadata about the saved file.
///
/// The destination filename is `{timestamp}_{random}.jpg` so that filenames
/// are both sortable and unique without a database lookup.
pub fn save_photo(source_path: &Path, app_data_dir: &Path) -> Result<PhotoData, CameraError> {
    if !source_path.exists() {
        return Err(CameraError::InvalidPath(format!(
            "Source file does not exist: {}",
            source_path.display()
        )));
    }

    let photos_dir = app_data_dir.join("photos");
    std::fs::create_dir_all(&photos_dir)?;

    let timestamp = Utc::now();
    let timestamp_str = timestamp.format("%Y%m%dT%H%M%S").to_string();

    // Simple random suffix — 8 hex characters from current nanoseconds.
    let random_suffix = format!("{:08x}", timestamp.timestamp_subsec_nanos());

    let filename = format!("{}_{}.jpg", timestamp_str, random_suffix);
    let dest_path = photos_dir.join(&filename);

    std::fs::copy(source_path, &dest_path)?;

    Ok(PhotoData {
        file_path: dest_path.to_string_lossy().into_owned(),
        timestamp: timestamp.to_rfc3339(),
        // Width and height are set to 0 for now; image-dimension reading can
        // be added later with an image crate without changing the interface.
        width: 0,
        height: 0,
    })
}
