//! iNaturalist Computer Vision API client for species identification.

use crate::db::schema::{SpeciesMatch, Taxonomy};
use std::time::Duration;
use thiserror::Error;
use tokio::time::sleep;

const INATURALIST_CV_URL: &str = "https://api.inaturalist.org/v1/computervisions/score_image";
const MAX_RETRIES: u32 = 3;
const MAX_RESULTS: usize = 5;

#[derive(Debug, Error)]
pub enum IdentificationError {
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),
    #[error("API error (status {status}): {message}")]
    Api { status: u16, message: String },
    #[error("IO error reading photo: {0}")]
    Io(#[from] std::io::Error),
    #[error("Rate limit exceeded after {0} retries")]
    RateLimitExceeded(u32),
}

/// Map iNaturalist conservation status text to IUCN codes.
fn map_conservation_status(status: &str) -> Option<String> {
    let code = match status.to_lowercase().as_str() {
        "least_concern" | "lc" => "LC",
        "near_threatened" | "nt" => "NT",
        "vulnerable" | "vu" => "VU",
        "endangered" | "en" => "EN",
        "critically_endangered" | "cr" => "CR",
        "extinct_in_the_wild" | "ew" => "EW",
        "extinct" | "ex" => "EX",
        _ => return None,
    };
    Some(code.to_string())
}

/// Extract taxonomy from the ancestors array by matching rank field names.
fn extract_taxonomy(ancestors: &[serde_json::Value]) -> Taxonomy {
    let mut taxonomy = Taxonomy {
        kingdom: None,
        phylum: None,
        class: None,
        order: None,
        family: None,
        genus: None,
    };

    for ancestor in ancestors {
        let rank = ancestor["rank"].as_str().unwrap_or("");
        let name = ancestor["name"].as_str().map(str::to_string);
        match rank {
            "kingdom" => taxonomy.kingdom = name,
            "phylum" => taxonomy.phylum = name,
            "class" => taxonomy.class = name,
            "order" => taxonomy.order = name,
            "family" => taxonomy.family = name,
            "genus" => taxonomy.genus = name,
            _ => {}
        }
    }

    taxonomy
}

/// Send a photo to the iNaturalist Computer Vision API and return the top matches.
/// Retries with exponential backoff on 429 rate-limit responses (max 3 retries).
pub async fn identify_from_photo(
    photo_path: &str,
    lat: Option<f64>,
    lng: Option<f64>,
) -> Result<Vec<SpeciesMatch>, IdentificationError> {
    let photo_bytes = tokio::fs::read(photo_path).await?;

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()?;

    let mut attempt = 0u32;
    loop {
        let file_part = reqwest::multipart::Part::bytes(photo_bytes.clone())
            .file_name("photo.jpg")
            .mime_str("image/jpeg")
            .map_err(|e| IdentificationError::Network(e))?;

        let form = reqwest::multipart::Form::new().part("image", file_part);

        let mut request = client.post(INATURALIST_CV_URL).multipart(form);

        // Attach optional location parameters as query params for better accuracy.
        if let (Some(lat_val), Some(lng_val)) = (lat, lng) {
            request = request.query(&[("lat", lat_val.to_string()), ("lng", lng_val.to_string())]);
        }

        let response: reqwest::Response = request.send().await?;
        let status = response.status();

        if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
            if attempt >= MAX_RETRIES {
                return Err(IdentificationError::RateLimitExceeded(attempt));
            }
            let delay_secs = 1u64 << attempt; // 1s, 2s, 4s
            sleep(Duration::from_secs(delay_secs)).await;
            attempt += 1;
            continue;
        }

        if !status.is_success() {
            let message: String = response.text().await.unwrap_or_default();
            return Err(IdentificationError::Api {
                status: status.as_u16(),
                message,
            });
        }

        let body: serde_json::Value = response.json().await?;
        let results = body["results"].as_array().cloned().unwrap_or_default();

        let matches: Vec<SpeciesMatch> = results
            .iter()
            .take(MAX_RESULTS)
            .filter_map(|result| {
                let taxon = &result["taxon"];
                let taxon_id = taxon["id"].as_i64()?;
                let scientific_name = taxon["name"].as_str()?.to_string();
                let common_name = taxon["preferred_common_name"]
                    .as_str()
                    .unwrap_or(&scientific_name)
                    .to_string();
                let confidence = result["combined_score"].as_f64().unwrap_or(0.0);

                let ancestors = taxon["ancestors"]
                    .as_array()
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                let taxonomy = extract_taxonomy(ancestors);

                let conservation_status = taxon["conservation_status"]["status_name"]
                    .as_str()
                    .and_then(map_conservation_status);

                let photo_url = taxon["default_photo"]["medium_url"]
                    .as_str()
                    .map(str::to_string);

                Some(SpeciesMatch {
                    taxon_id,
                    common_name,
                    scientific_name,
                    confidence,
                    taxonomy,
                    conservation_status,
                    photo_url,
                })
            })
            .collect();

        return Ok(matches);
    }
}
