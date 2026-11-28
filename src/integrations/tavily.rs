//! Tavily API client for real-time music theory, BPM, scale, and genre research.

use anyhow::{Context, Result, bail};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

const TAVILY_SEARCH_URL: &str = "https://api.tavily.com/search";

#[derive(Serialize)]
struct TavilySearchRequest<'a> {
    query: String,
    search_depth: &'a str,
    max_results: u8,
    include_answer: bool,
}

#[derive(Debug, Deserialize)]
pub struct TavilySearchResponse {
    pub answer: Option<String>,
    pub results: Vec<TavilyResult>,
}

#[derive(Debug, Deserialize)]
pub struct TavilyResult {
    pub title: String,
    pub url: String,
    pub content: String,
}

/// Research a musical genre's typical BPM, scales, chord progressions, and drum patterns via Tavily.
pub async fn research_style(genre: &str) -> Result<TavilySearchResponse> {
    let api_key = std::env::var("TAVILY_API_KEY")
        .context("TAVILY_API_KEY is not set (add it to .env for Tavily research)")?;
    if api_key.trim().is_empty() {
        bail!("TAVILY_API_KEY is empty");
    }

    let client = Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .context("failed to build HTTP client")?;

    let payload = TavilySearchRequest {
        query: format!(
            "{genre} music theory typical BPM tempo scales chord progressions drum groove instrumentation"
        ),
        search_depth: "basic",
        max_results: 5,
        include_answer: true,
    };

    let resp = client
        .post(TAVILY_SEARCH_URL)
        .bearer_auth(api_key)
        .json(&payload)
        .send()
        .await
        .context("failed to call Tavily Search API")?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        bail!("Tavily API returned HTTP {status}: {body}");
    }

    resp.json::<TavilySearchResponse>()
        .await
        .context("failed to decode Tavily response JSON")
}

/// Format Tavily research results into a compact context string suitable for prompt enrichment.
pub fn format_context(resp: &TavilySearchResponse) -> String {
    let mut out = String::new();
    if let Some(answer) = &resp.answer {
        out.push_str("Summary: ");
        out.push_str(answer.trim());
        out.push('\n');
    }
    for (idx, r) in resp.results.iter().take(3).enumerate() {
        let snippet: String = r.content.chars().take(280).collect();
        out.push_str(&format!(
            "[{}] {} ({}): {}\n",
            idx + 1,
            r.title,
            r.url,
            snippet
        ));
    }
    out
}
