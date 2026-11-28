//! Stdio JSON-RPC 2.0 MCP Client (`McpAudioClient`) for steering `labs/audio-engine`.
//!
//! Spawns `nullfunk mcp` (or a custom `--engine-bin` path) over stdin/stdout pipes,
//! executes the MCP `initialize` + `notifications/initialized` + `tools/list` handshake,
//! and provides typed wrappers for steering the audio engine.

use crate::schema::DjDirective;
use crate::translator::McpToolCall;
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::Path;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};

pub struct McpAudioClient {
    child: Child,
    stdin: ChildStdin,
    stdout_lines: Lines<BufReader<ChildStdout>>,
    next_id: u64,
    available_tools: HashSet<String>,
}

impl McpAudioClient {
    /// Spawn `labs/audio-engine` in MCP stdio mode (`<engine_bin> mcp [--no-audio]`).
    pub async fn spawn(engine_bin: &Path, no_audio: bool) -> Result<Self> {
        let mut cmd = Command::new(engine_bin);
        cmd.arg("mcp");
        if no_audio {
            cmd.arg("--no-audio");
        }
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());

        let mut child = cmd.spawn().with_context(|| {
            format!(
                "failed to spawn audio-engine MCP server at '{}'",
                engine_bin.display()
            )
        })?;

        let stdin = child
            .stdin
            .take()
            .context("failed to capture audio-engine stdin")?;
        let stdout = child
            .stdout
            .take()
            .context("failed to capture audio-engine stdout")?;

        let mut client = Self {
            child,
            stdin,
            stdout_lines: BufReader::new(stdout).lines(),
            next_id: 1,
            available_tools: HashSet::new(),
        };

        client.initialize().await?;
        let tools = client.list_tools().await?;
        client.available_tools = tools.into_iter().collect();
        Ok(client)
    }

    async fn send_raw(&mut self, msg: &Value) -> Result<()> {
        let mut line = serde_json::to_string(msg)?;
        line.push('\n');
        self.stdin
            .write_all(line.as_bytes())
            .await
            .context("failed to write JSON-RPC message to audio-engine stdin")?;
        self.stdin.flush().await?;
        Ok(())
    }

    async fn request(&mut self, method: &str, params: Value) -> Result<Value> {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);

        let req = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params
        });
        self.send_raw(&req).await?;

        while let Some(line) = self.stdout_lines.next_line().await? {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let resp: Value = serde_json::from_str(trimmed).with_context(|| {
                format!("invalid JSON-RPC response from audio-engine: {trimmed}")
            })?;
            if resp.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            if let Some(err) = resp.get("error") {
                bail!("MCP error for '{method}': {err}");
            }
            return Ok(resp.get("result").cloned().unwrap_or(Value::Null));
        }

        bail!("audio-engine MCP server closed stdout before replying to '{method}'")
    }

    async fn notify(&mut self, method: &str, params: Value) -> Result<()> {
        let note = json!({
            "jsonrpc": "2.0",
            "method": method,
            "params": params
        });
        self.send_raw(&note).await
    }

    /// Perform the standard MCP `initialize` handshake + `notifications/initialized`.
    pub async fn initialize(&mut self) -> Result<Value> {
        let result = self
            .request(
                "initialize",
                json!({
                    "protocolVersion": "2024-11-05",
                    "capabilities": {},
                    "clientInfo": {
                        "name": "nullfunk-radio-director",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }),
            )
            .await?;
        self.notify("notifications/initialized", json!({})).await?;
        Ok(result)
    }

    /// Query `tools/list` and return the advertised tool names.
    pub async fn list_tools(&mut self) -> Result<Vec<String>> {
        let res = self.request("tools/list", json!({})).await?;
        let names = res
            .get("tools")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|t| t.get("name").and_then(Value::as_str).map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        Ok(names)
    }

    /// Invoke any MCP tool via `tools/call` and parse its text JSON payload if present.
    pub async fn call_tool(&mut self, name: &str, arguments: Value) -> Result<Value> {
        let res = self
            .request(
                "tools/call",
                json!({
                    "name": name,
                    "arguments": arguments
                }),
            )
            .await?;

        let is_error = res.get("isError").and_then(Value::as_bool).unwrap_or(false);
        let text = res
            .get("content")
            .and_then(Value::as_array)
            .and_then(|arr| arr.first())
            .and_then(|item| item.get("text"))
            .and_then(Value::as_str)
            .unwrap_or("");

        if is_error {
            bail!("MCP tool '{name}' failed: {text}");
        }

        if let Ok(parsed) = serde_json::from_str::<Value>(text) {
            Ok(parsed)
        } else {
            Ok(json!({ "text": text }))
        }
    }

    /// Execute a translated `McpToolCall`, automatically adapting tool names to match
    /// the spawned `audio-engine` server's advertised capabilities.
    pub async fn execute_tool_call(&mut self, call: &McpToolCall) -> Result<Value> {
        if call.tool == "apply_dj_directive" {
            let candidate = call
                .arguments
                .get("directive")
                .cloned()
                .unwrap_or_else(|| call.arguments.clone());
            if let Ok(directive) = serde_json::from_value::<DjDirective>(candidate) {
                return self.apply_dj_directive(&directive).await;
            }
        }
        self.call_tool(&call.tool, call.arguments.clone()).await
    }

    /// Typed convenience wrapper: fetch current radio state from `audio-engine`.
    pub async fn get_radio_state(&mut self) -> Result<Value> {
        if self.available_tools.contains("get_radio_state") {
            self.call_tool("get_radio_state", json!({})).await
        } else {
            let session = self.call_tool("get_session_state", json!({})).await?;
            Ok(session.get("radio").cloned().unwrap_or(session))
        }
    }

    /// Typed convenience wrapper: apply a validated `DjDirective`.
    pub async fn apply_dj_directive(&mut self, directive: &DjDirective) -> Result<Value> {
        let safe = directive.clone().clamped();
        if self.available_tools.contains("apply_dj_directive") {
            self.call_tool("apply_dj_directive", json!({ "directive": safe }))
                .await
        } else {
            self.call_tool("direct_radio_dj", json!({ "directive": safe }))
                .await
        }
    }

    /// Typed convenience wrapper: update radio DSP macros (`rain`, `night`, `radio_static`, etc.).
    pub async fn set_radio_macros(&mut self, macros: Value) -> Result<Value> {
        self.call_tool("set_radio_macros", macros).await
    }

    /// Typed convenience wrapper: tune the FM dial directly.
    pub async fn tune_radio(&mut self, frequency_mhz: f32, play: Option<bool>) -> Result<Value> {
        let mut args = json!({
            "frequency_mhz": frequency_mhz.clamp(87.5, 108.0)
        });
        if let Some(p) = play {
            args["play"] = json!(p);
        }
        self.call_tool("tune_radio", args).await
    }

    /// Typed convenience wrapper: trigger an immediate generative transition / mutation.
    pub async fn trigger_transition(&mut self) -> Result<Value> {
        if self.available_tools.contains("trigger_transition") {
            self.call_tool("trigger_transition", json!({ "style": "evolve_now" }))
                .await
        } else {
            self.call_tool("mutate_radio", json!({})).await
        }
    }

    /// Gracefully shut down the spawned `audio-engine` child process.
    pub async fn shutdown(mut self) -> Result<()> {
        drop(self.stdin);
        let _ = self.child.kill().await;
        let _ = self.child.wait().await;
        Ok(())
    }
}
