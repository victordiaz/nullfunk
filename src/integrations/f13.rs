//! F13 visual generation client for precision cover art & editable SVG vector visuals.

use anyhow::{Context, Result, bail};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Serialize)]
struct F13GenerateRequest<'a> {
    prompt: &'a str,
    format: &'a str,
}

#[derive(Deserialize)]
struct F13GenerateResponse {
    svg: Option<String>,
    image_base64: Option<String>,
    url: Option<String>,
}

/// Request precision cover art from the F13 API (HTTPS only, explicit timeout).
/// Returns raw file bytes (SVG text or decoded image payload).
pub async fn generate_cover_art(prompt: &str) -> Result<(Vec<u8>, &'static str)> {
    let api_key = std::env::var("F13_API_KEY")
        .context("F13_API_KEY is not set (add it to .env for F13 cover art)")?;
    if api_key.trim().is_empty() {
        bail!("F13_API_KEY is empty");
    }

    let api_url = std::env::var("F13_API_URL")
        .unwrap_or_else(|_| "https://api.f13.com/v1/generate".to_string());
    if !api_url.starts_with("https://") {
        bail!("Refusing non-HTTPS F13_API_URL '{api_url}'");
    }

    let client = Client::builder()
        .timeout(Duration::from_secs(45))
        .build()
        .context("failed to build HTTP client")?;

    let payload = F13GenerateRequest {
        prompt,
        format: "svg",
    };

    let resp = client
        .post(&api_url)
        .bearer_auth(api_key)
        .json(&payload)
        .send()
        .await
        .context("failed to call F13 API")?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        bail!("F13 API returned HTTP {status}: {body}");
    }

    let content_type = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_lowercase();

    if content_type.contains("image/svg+xml") {
        return Ok((resp.bytes().await?.to_vec(), "svg"));
    }
    if content_type.contains("image/png") {
        return Ok((resp.bytes().await?.to_vec(), "png"));
    }

    let parsed: F13GenerateResponse = resp
        .json()
        .await
        .context("failed to decode F13 JSON response")?;

    if let Some(svg) = parsed.svg {
        return Ok((svg.into_bytes(), "svg"));
    }
    if let Some(url) = parsed.url {
        if !url.starts_with("https://") {
            bail!("Refusing non-HTTPS asset URL returned by F13");
        }
        let bytes = client.get(&url).send().await?.bytes().await?.to_vec();
        return Ok((bytes, "png"));
    }
    if let Some(raw_b64) = parsed.image_base64 {
        return Ok((raw_b64.into_bytes(), "b64"));
    }

    bail!("F13 API response did not contain svg, url, or image_base64")
}
