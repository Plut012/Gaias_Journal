//! Art generation service — provider-agnostic image generation via an OpenAI-compatible API.
//! Configure via environment variables:
//!   ART_API_KEY  — required; API key for the image generation provider
//!   ART_API_URL  — optional; defaults to the OpenAI DALL-E endpoint

use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use std::path::Path;
use thiserror::Error;

const DEFAULT_API_URL: &str = "https://api.openai.com/v1/images/generations";

#[derive(Debug, Error)]
pub enum ArtError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("API error: {0}")]
    Api(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("No API key configured")]
    NoApiKey,
}

/// Build a Mucha-meets-Game-Boy style prompt for the given species.
pub fn build_prompt(
    common_name: &str,
    scientific_name: &str,
    taxonomy_class: Option<&str>,
) -> String {
    let class_modifier = match taxonomy_class {
        Some("Aves") => "perched pose, detailed plumage",
        Some("Mammalia") => "profile portrait, natural pose",
        Some("Plantae") | Some("Magnoliopsida") | Some("Liliopsida") => {
            "botanical illustration style, showing flower or leaf detail"
        }
        Some("Insecta") => "specimen display style, wings spread if applicable",
        Some("Fungi") => "growing from substrate, cap and stem detail",
        Some("Reptilia") | Some("Amphibia") => "natural resting pose",
        _ => "natural portrait",
    };

    format!(
        "64x64 pixel art portrait of a {common_name} ({scientific_name}), art nouveau style \
inspired by Alphonse Mucha, earth tone palette (moss green, bark brown, amber, slate blue), \
decorative organic flowing lines, centered composition, clean edges, Game Boy aesthetic, \
limited color palette, {class_modifier}"
    )
}

/// Call the image generation API and return raw image bytes.
/// Reads ART_API_KEY (required) and ART_API_URL (optional) from the environment.
pub async fn generate_art(prompt: &str) -> Result<Vec<u8>, ArtError> {
    let api_key = std::env::var("ART_API_KEY").map_err(|_| ArtError::NoApiKey)?;
    let api_url =
        std::env::var("ART_API_URL").unwrap_or_else(|_| DEFAULT_API_URL.to_string());

    let client = reqwest::Client::new();

    let body = serde_json::json!({
        "model": "dall-e-3",
        "prompt": prompt,
        "n": 1,
        "size": "1024x1024",
        "response_format": "b64_json"
    });

    // Attempt with a single retry on rate-limit (HTTP 429).
    let response = {
        let resp = client
            .post(&api_url)
            .bearer_auth(&api_key)
            .json(&body)
            .send()
            .await?;

        if resp.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
            // Wait briefly then retry once.
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            client
                .post(&api_url)
                .bearer_auth(&api_key)
                .json(&body)
                .send()
                .await?
        } else {
            resp
        }
    };

    if !response.status().is_success() {
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        return Err(ArtError::Api(format!("HTTP {status}: {text}")));
    }

    let json: serde_json::Value = response.json().await?;

    let b64 = json
        .get("data")
        .and_then(|d| d.get(0))
        .and_then(|item| item.get("b64_json"))
        .and_then(|v| v.as_str())
        .ok_or_else(|| ArtError::Api("Unexpected API response shape".to_string()))?;

    let image_bytes = BASE64
        .decode(b64)
        .map_err(|e| ArtError::Api(format!("Base64 decode error: {e}")))?;

    Ok(image_bytes)
}

/// Save raw image bytes to `{app_data}/sprites/{species_id}.png`.
/// Returns the absolute path as a String.
pub fn save_art(
    image_bytes: &[u8],
    species_id: i64,
    app_data_dir: &Path,
) -> Result<String, ArtError> {
    let sprites_dir = app_data_dir.join("sprites");
    std::fs::create_dir_all(&sprites_dir)?;

    let file_path = sprites_dir.join(format!("{species_id}.png"));
    std::fs::write(&file_path, image_bytes)?;

    Ok(file_path.to_string_lossy().into_owned())
}

/// Check whether art has already been generated for this species.
/// Returns the file path if found, None otherwise.
pub fn get_cached_art_path(species_id: i64, app_data_dir: &Path) -> Option<String> {
    let file_path = app_data_dir
        .join("sprites")
        .join(format!("{species_id}.png"));
    if file_path.exists() {
        Some(file_path.to_string_lossy().into_owned())
    } else {
        None
    }
}
