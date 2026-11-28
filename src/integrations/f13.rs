//! F13 visual generation client for precision cover art, logos, and editable SVG vectors.
//! Implements the official F13 `POST /v1/generations` SSE streaming wire protocol.

use anyhow::{Context, Result, bail};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

const DEFAULT_F13_URL: &str = "https://api.f13.com/v1/generations";

#[derive(Serialize)]
struct F13GenerationRequest<'a> {
    prompt: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    accent: Option<&'a str>,
}

#[derive(Deserialize)]
struct F13SseFrame {
    #[serde(rename = "type")]
    frame_type: String,
    text: Option<String>,
    code: Option<String>,
    message: Option<String>,
}

/// Request precision SVG artwork from the F13 API (HTTPS only, explicit timeout).
/// Streams SSE `delta` frames from `POST /v1/generations` and returns the assembled SVG bytes.
pub async fn generate_cover_art(prompt: &str) -> Result<(Vec<u8>, &'static str)> {
    generate_svg_with_accent(prompt, None).await
}

/// Request precision SVG artwork from F13 with an optional `#rrggbb` accent color.
pub async fn generate_svg_with_accent(
    prompt: &str,
    accent: Option<&str>,
) -> Result<(Vec<u8>, &'static str)> {
    let api_key = std::env::var("F13_API_KEY")
        .context("F13_API_KEY is not set (add it to .env for F13 cover art)")?;
    if api_key.trim().is_empty() {
        bail!("F13_API_KEY is empty");
    }

    let raw_url = std::env::var("F13_API_URL").unwrap_or_else(|_| DEFAULT_F13_URL.to_string());
    // Auto-upgrade legacy /v1/generate URL to official /v1/generations endpoint.
    let api_url = if raw_url.ends_with("/v1/generate") {
        format!("{raw_url}s")
    } else {
        raw_url
    };
    if !api_url.starts_with("https://") {
        bail!("Refusing non-HTTPS F13_API_URL '{api_url}'");
    }

    let client = Client::builder()
        .timeout(Duration::from_secs(90))
        .build()
        .context("failed to build HTTP client")?;

    let payload = F13GenerationRequest { prompt, accent };

    let resp = client
        .post(&api_url)
        .bearer_auth(api_key)
        .header(reqwest::header::ACCEPT, "text/event-stream")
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

    // Parse SSE stream (delta* -> saved? -> done | error)
    let body = resp
        .text()
        .await
        .context("failed reading F13 SSE stream body")?;
    let mut svg = String::new();

    for line in body.lines() {
        let trimmed = line.trim();
        let Some(data) = trimmed.strip_prefix("data:") else {
            continue;
        };
        let data = data.trim();
        if data.is_empty() || data == "[DONE]" {
            continue;
        }
        if let Ok(frame) = serde_json::from_str::<F13SseFrame>(data) {
            match frame.frame_type.as_str() {
                "delta" => {
                    if let Some(chunk) = frame.text {
                        svg.push_str(&chunk);
                    }
                }
                "error" => {
                    let code = frame.code.unwrap_or_else(|| "unknown".to_string());
                    let msg = frame
                        .message
                        .unwrap_or_else(|| "generation failed".to_string());
                    bail!("F13 stream error ({code}): {msg}");
                }
                _ => {}
            }
        }
    }

    let trimmed_svg = svg.trim();
    if trimmed_svg.is_empty() {
        bail!("F13 API stream completed without returning SVG markup");
    }
    Ok((trimmed_svg.as_bytes().to_vec(), "svg"))
}
