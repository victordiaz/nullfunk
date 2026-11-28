//! F13 Espresso API client for precision editable SVG vector graphics.
//! Implements the official Big Berlin Hack F13 Espresso OpenAI-compatible endpoint:
//! `POST https://ls-espresso-openai-yezmxbhcwq-ew.a.run.app/v1/chat/completions` (`model: "espresso"`).

use anyhow::{Context, Result, bail};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

pub const DEFAULT_F13_ESPRESSO_URL: &str =
    "https://ls-espresso-openai-yezmxbhcwq-ew.a.run.app/v1/chat/completions";

#[derive(Serialize)]
struct EspressoMessage<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Serialize)]
struct EspressoRequest<'a> {
    model: &'a str,
    messages: Vec<EspressoMessage<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    labels: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    photo: Option<bool>,
}

#[derive(Deserialize)]
struct EspressoResponse {
    choices: Vec<EspressoChoice>,
}

#[derive(Deserialize)]
struct EspressoChoice {
    message: EspressoMessageContent,
}

#[derive(Deserialize)]
struct EspressoMessageContent {
    content: String,
}

/// Request a precision SVG vector graphic from F13 Espresso (HTTPS only, 300s timeout, no retries).
pub async fn generate_cover_art(prompt: &str) -> Result<(Vec<u8>, &'static str)> {
    generate_svg(prompt, None, None).await
}

/// Request a precision SVG vector graphic from F13 Espresso with optional `labels` and `language`.
pub async fn generate_svg(
    prompt: &str,
    labels: Option<bool>,
    language: Option<&str>,
) -> Result<(Vec<u8>, &'static str)> {
    let api_key = std::env::var("F13_API_KEY")
        .or_else(|_| std::env::var("ESPRESSO_API_KEY"))
        .context("F13_API_KEY (or ESPRESSO_API_KEY) is not set in .env")?;
    if api_key.trim().is_empty() {
        bail!("F13_API_KEY is empty");
    }

    let api_url =
        std::env::var("F13_API_URL").unwrap_or_else(|_| DEFAULT_F13_ESPRESSO_URL.to_string());
    if !api_url.starts_with("https://") {
        bail!("Refusing non-HTTPS F13_API_URL '{api_url}'");
    }

    // Per F13 Espresso docs: allow up to 300s, non-streamed JSON response.
    let client = Client::builder()
        .timeout(Duration::from_secs(300))
        .build()
        .context("failed to build HTTP client")?;

    let payload = EspressoRequest {
        model: "espresso",
        messages: vec![EspressoMessage {
            role: "user",
            content: prompt,
        }],
        labels,
        language,
        photo: None,
    };

    let resp = client
        .post(&api_url)
        .bearer_auth(api_key.trim())
        .json(&payload)
        .send()
        .await
        .context("failed to call F13 Espresso API")?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        bail!("F13 Espresso API returned HTTP {status}: {body}");
    }

    let parsed: EspressoResponse = resp
        .json()
        .await
        .context("failed to decode F13 Espresso JSON response")?;

    let svg = parsed
        .choices
        .first()
        .map(|c| c.message.content.trim())
        .filter(|s| !s.is_empty())
        .context("F13 Espresso API returned empty SVG content")?;

    Ok((svg.as_bytes().to_vec(), "svg"))
}
