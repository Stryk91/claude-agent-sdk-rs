//! Transport layer for communicating with Claude Code CLI.
//!
//! The transport handles subprocess management, stdin/stdout communication,
//! and JSON message parsing.

use crate::errors::{Result, SdkError};
use crate::types::{ClaudeAgentOptions, StreamingEvent, StreamError};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::sync::Mutex;
use tracing::{debug, info, warn};

/// Log to GUI display file
fn gui_log(level: &str, msg: &str) {
    let path = r"X:\dev\claude-agent-sdk-rs\kalic.log";
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        use std::time::SystemTime;
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default();
        let secs = now.as_secs() % 86400;
        let h = (secs / 3600 + 11) % 24; // UTC to EST-ish
        let m = (secs % 3600) / 60;
        let s = secs % 60;
        let _ = writeln!(f, "[{:02}:{:02}:{:02}] [{}] {}", h, m, s, level, msg);
    }
}

/// Default maximum buffer size (1MB).
const DEFAULT_MAX_BUFFER_SIZE: usize = 1024 * 1024;

/// Minimum required Claude Code version.
const MINIMUM_CLAUDE_CODE_VERSION: &str = "2.0.0";

/// Transport trait for CLI communication.
#[allow(async_fn_in_trait)]
pub trait Transport: Send + Sync {
    /// Connect to the CLI.
    async fn connect(&mut self) -> Result<()>;

    /// Write data to the CLI stdin.
    async fn write(&self, data: &str) -> Result<()>;

    /// Close the stdin stream.
    async fn end_input(&self) -> Result<()>;

    /// Read messages from the CLI stdout.
    async fn read_message(&mut self) -> Result<Option<serde_json::Value>>;

    /// Close the transport.
    async fn close(&mut self) -> Result<()>;

    /// Check if transport is ready.
    fn is_ready(&self) -> bool;
}

/// Subprocess transport using Claude Code CLI.
pub struct SubprocessTransport {
    prompt: PromptInput,
    options: ClaudeAgentOptions,
    cli_path: PathBuf,
    process: Option<Child>,
    stdin: Option<Mutex<ChildStdin>>,
    stdout_reader: Option<BufReader<ChildStdout>>,
    ready: bool,
    max_buffer_size: usize,
    json_buffer: String,
}

/// Prompt input variants.
pub enum PromptInput {
    /// Single string prompt (one-shot mode).
    Single(String),
    /// Streaming mode (bidirectional).
    Streaming,
}

impl SubprocessTransport {
    /// Create a new subprocess transport.
    pub fn new(prompt: PromptInput, options: ClaudeAgentOptions) -> Result<Self> {
        let cli_path = if let Some(path) = &options.cli_path {
            path.clone()
        } else {
            find_cli()?
        };

        let max_buffer_size = options.max_buffer_size.unwrap_or(DEFAULT_MAX_BUFFER_SIZE);

        Ok(Self {
            prompt,
            options,
            cli_path,
            process: None,
            stdin: None,
            stdout_reader: None,
            ready: false,
            max_buffer_size,
            json_buffer: String::new(),
        })
    }

    /// Build the CLI command with all arguments.
    fn build_command(&self) -> Command {
        let cli_path_str = self.cli_path.to_string_lossy();

        // Handle .cmd/.bat files on Windows - need to run via cmd.exe
        let mut cmd = if cli_path_str.ends_with(".cmd") || cli_path_str.ends_with(".bat") {
            let mut c = Command::new("cmd.exe");
            c.args(["/c", &cli_path_str]);
            c
        } else {
            Command::new(&self.cli_path)
        };

        // Base arguments
        cmd.args(["--output-format", "stream-json", "--verbose"]);

        // System prompt
        match &self.options.system_prompt {
            None => {
                cmd.args(["--system-prompt", ""]);
            }
            Some(crate::types::SystemPrompt::Text(text)) => {
                cmd.args(["--system-prompt", text]);
            }
            Some(crate::types::SystemPrompt::Preset(preset)) => {
                if let Some(append) = &preset.append {
                    cmd.args(["--append-system-prompt", append]);
                }
            }
        }

        // Tools
        if let Some(tools) = &self.options.tools {
            match tools {
                crate::types::ToolsConfig::List(list) => {
                    if list.is_empty() {
                        cmd.args(["--tools", ""]);
                    } else {
                        cmd.args(["--tools", &list.join(",")]);
                    }
                }
                crate::types::ToolsConfig::Preset { .. } => {
                    cmd.args(["--tools", "default"]);
                }
            }
        }

        // Allowed tools
        if !self.options.allowed_tools.is_empty() {
            cmd.args(["--allowedTools", &self.options.allowed_tools.join(",")]);
        }

        // Max turns
        if let Some(turns) = self.options.max_turns {
            cmd.args(["--max-turns", &turns.to_string()]);
        }

        // Max budget
        if let Some(budget) = self.options.max_budget_usd {
            cmd.args(["--max-budget-usd", &budget.to_string()]);
        }

        // Disallowed tools
        if !self.options.disallowed_tools.is_empty() {
            cmd.args(["--disallowedTools", &self.options.disallowed_tools.join(",")]);
        }

        // Model
        if let Some(model) = &self.options.model {
            cmd.args(["--model", model]);
        }

        // Fallback model
        if let Some(model) = &self.options.fallback_model {
            cmd.args(["--fallback-model", model]);
        }

        // Betas
        if !self.options.betas.is_empty() {
            cmd.args(["--betas", &self.options.betas.join(",")]);
        }

        // Permission prompt tool
        if let Some(tool) = &self.options.permission_prompt_tool_name {
            cmd.args(["--permission-prompt-tool", tool]);
        }

        // Permission mode
        if let Some(mode) = &self.options.permission_mode {
            let mode_str = match mode {
                crate::types::PermissionMode::Default => "default",
                crate::types::PermissionMode::AcceptEdits => "acceptEdits",
                crate::types::PermissionMode::Plan => "plan",
                crate::types::PermissionMode::BypassPermissions => "bypassPermissions",
            };
            cmd.args(["--permission-mode", mode_str]);
        }

        // Continue conversation
        if self.options.continue_conversation {
            cmd.arg("--continue");
        }

        // Resume session
        if let Some(session) = &self.options.resume {
            cmd.args(["--resume", session]);
        }

        // Settings
        if let Some(settings) = &self.options.settings {
            cmd.args(["--settings", settings]);
        }

        // Additional directories
        for dir in &self.options.add_dirs {
            cmd.args(["--add-dir", &dir.to_string_lossy()]);
        }

        // MCP servers
        if !self.options.mcp_servers.is_empty() {
            let mcp_config = serde_json::json!({
                "mcpServers": self.options.mcp_servers
            });
            cmd.args(["--mcp-config", &mcp_config.to_string()]);
        }

        // Partial messages
        if self.options.include_partial_messages {
            cmd.arg("--include-partial-messages");
        }

        // Fork session
        if self.options.fork_session {
            cmd.arg("--fork-session");
        }

        // Agents
        if let Some(agents) = &self.options.agents {
            let agents_json = serde_json::to_string(agents).unwrap_or_default();
            cmd.args(["--agents", &agents_json]);
        }

        // Setting sources
        if let Some(sources) = &self.options.setting_sources {
            cmd.args(["--setting-sources", &sources.join(",")]);
        } else {
            cmd.args(["--setting-sources", ""]);
        }

        // Plugins
        for plugin in &self.options.plugins {
            if plugin.plugin_type == "local" {
                cmd.args(["--plugin-dir", &plugin.path]);
            }
        }

        // Extra args
        for (flag, value) in &self.options.extra_args {
            match value {
                Some(v) => {
                    cmd.args([&format!("--{}", flag), v]);
                }
                None => {
                    cmd.arg(&format!("--{}", flag));
                }
            }
        }

        // Max thinking tokens
        if let Some(tokens) = self.options.max_thinking_tokens {
            cmd.args(["--max-thinking-tokens", &tokens.to_string()]);
        }

        // Output format (JSON schema)
        if let Some(format) = &self.options.output_format {
            if let Some(obj) = format.as_object() {
                if obj.get("type").and_then(|v| v.as_str()) == Some("json_schema") {
                    if let Some(schema) = obj.get("schema") {
                        cmd.args(["--json-schema", &schema.to_string()]);
                    }
                }
            }
        }

        // Always use stream-json input for reliability
        // Passing prompts via stdin avoids shell escaping issues
        cmd.args(["--input-format", "stream-json"]);

        // Log the prompt for GUI visibility
        if let PromptInput::Single(prompt) = &self.prompt {
            gui_log("PROMPT", &format!(">>> {}", prompt));
        }

        // Working directory
        if let Some(cwd) = &self.options.cwd {
            cmd.current_dir(cwd);
        }

        // Environment variables
        cmd.envs(&self.options.env);
        cmd.env("CLAUDE_CODE_ENTRYPOINT", "sdk-rs");
        cmd.env("CLAUDE_AGENT_SDK_VERSION", env!("CARGO_PKG_VERSION"));

        if self.options.enable_file_checkpointing {
            cmd.env("CLAUDE_CODE_ENABLE_SDK_FILE_CHECKPOINTING", "true");
        }

        // IO setup
        cmd.stdin(Stdio::piped());
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::null());

        cmd
    }

    /// Read a single streaming event from the CLI.
    ///
    /// This method is used when `include_partial_messages` is enabled,
    /// parsing raw JSON into strongly-typed `StreamingEvent` variants.
    pub async fn read_streaming_event(&mut self) -> Result<Option<StreamingEvent>> {
        let value = match self.read_message_internal().await? {
            Some(v) => v,
            None => return Ok(None),
        };

        parse_streaming_event(&value)
    }

    /// Internal read_message implementation (shared between read_message and read_streaming_event).
    async fn read_message_internal(&mut self) -> Result<Option<serde_json::Value>> {
        let reader = self.stdout_reader.as_mut().ok_or_else(|| {
            SdkError::not_ready("Transport not connected")
        })?;

        let mut line = String::new();

        loop {
            line.clear();
            let bytes_read = reader.read_line(&mut line).await.map_err(|e| {
                SdkError::connection(format!("Failed to read from stdout: {}", e))
            })?;

            if bytes_read == 0 {
                return Ok(None);
            }

            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }

            self.json_buffer.push_str(trimmed);

            if self.json_buffer.len() > self.max_buffer_size {
                self.json_buffer.clear();
                return Err(SdkError::json_decode(
                    format!("JSON message exceeded maximum buffer size of {} bytes", self.max_buffer_size),
                    serde_json::from_str::<()>("").unwrap_err(),
                ));
            }

            match serde_json::from_str::<serde_json::Value>(&self.json_buffer) {
                Ok(value) => {
                    self.json_buffer.clear();
                    return Ok(Some(value));
                }
                Err(_) => {
                    continue;
                }
            }
        }
    }
}

/// Parse a JSON value into a StreamingEvent.
///
/// This handles both native Anthropic SSE-style events and legacy
/// Claude CLI message types, converting them appropriately.
///
/// Claude CLI wraps SSE events as: `{"type":"stream_event","event":{...}}`
pub fn parse_streaming_event(value: &serde_json::Value) -> Result<Option<StreamingEvent>> {
    let msg_type = value.get("type").and_then(|v| v.as_str()).unwrap_or("");

    // Handle Claude CLI stream_event wrapper
    if msg_type == "stream_event" {
        if let Some(inner_event) = value.get("event") {
            // Try to parse the inner event as StreamingEvent
            if let Ok(event) = serde_json::from_value::<StreamingEvent>(inner_event.clone()) {
                return Ok(Some(event));
            }
            debug!("Failed to parse inner stream_event: {:?}", inner_event);
        }
        return Ok(None);
    }

    // Try direct SSE event parsing (for raw Anthropic format)
    if let Ok(event) = serde_json::from_value::<StreamingEvent>(value.clone()) {
        return Ok(Some(event));
    }

    // Fallback: Convert legacy Claude CLI message types
    match msg_type {
        "assistant" => {
            // Legacy complete assistant message - convert to message_start
            // This is for backward compatibility when partial messages aren't available
            if let Some(message) = value.get("message") {
                if let Ok(partial) = serde_json::from_value(message.clone()) {
                    return Ok(Some(StreamingEvent::MessageStart { message: partial }));
                }
            }
            Ok(None)
        }
        "result" => {
            // Result message indicates end of stream
            Ok(Some(StreamingEvent::MessageStop))
        }
        "system" => {
            // System messages are informational, treat as ping
            Ok(Some(StreamingEvent::Ping))
        }
        "error" => {
            let error_msg = value
                .get("message")
                .and_then(|m| m.as_str())
                .unwrap_or("Unknown error")
                .to_string();
            Ok(Some(StreamingEvent::Error {
                error: StreamError {
                    error_type: "error".to_string(),
                    message: error_msg,
                },
            }))
        }
        _ => {
            // Unknown type - skip
            debug!("Unknown streaming event type: {}", msg_type);
            Ok(None)
        }
    }
}

impl Transport for SubprocessTransport {
    async fn connect(&mut self) -> Result<()> {
        if self.process.is_some() {
            return Ok(());
        }

        // Check version (optional)
        if std::env::var("CLAUDE_AGENT_SDK_SKIP_VERSION_CHECK").is_err() {
            if let Err(e) = check_claude_version(&self.cli_path).await {
                warn!("Version check failed: {}", e);
            }
        }

        let mut cmd = self.build_command();

        // Log the command being run
        debug!("Spawning command: {:?}", cmd);

        let mut child = cmd.spawn().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                SdkError::cli_not_found(format!("Claude Code not found at: {:?}", self.cli_path))
            } else {
                SdkError::connection(format!("Failed to start Claude Code: {}", e))
            }
        })?;

        debug!("Process spawned, PID: {:?}", child.id());

        let stdout = child.stdout.take().ok_or_else(|| {
            SdkError::connection("Failed to capture stdout")
        })?;

        // Always capture stdin - we need it to send the prompt
        let mut stdin = child.stdin.take().ok_or_else(|| {
            SdkError::connection("Failed to capture stdin")
        })?;

        // Handle stdin based on mode
        match &self.prompt {
            PromptInput::Streaming => {
                // Streaming mode: keep stdin open for writing
                self.stdin = Some(Mutex::new(stdin));
            }
            PromptInput::Single(prompt) => {
                // Single-shot mode: write prompt as JSON message then close stdin
                use tokio::io::AsyncWriteExt;

                let message = serde_json::json!({
                    "type": "user",
                    "message": {
                        "role": "user",
                        "content": prompt
                    }
                });

                let data = format!("{}\n", message.to_string());
                stdin.write_all(data.as_bytes()).await.map_err(|e| {
                    SdkError::connection(format!("Failed to write prompt to stdin: {}", e))
                })?;
                stdin.flush().await.map_err(|e| {
                    SdkError::connection(format!("Failed to flush stdin: {}", e))
                })?;

                // Close stdin to signal end of input
                drop(stdin);
                debug!("Prompt sent via stdin, stdin closed");
            }
        }

        self.stdout_reader = Some(BufReader::new(stdout));
        self.process = Some(child);
        self.ready = true;

        info!("Connected to Claude Code CLI");
        Ok(())
    }

    async fn write(&self, data: &str) -> Result<()> {
        let stdin = self.stdin.as_ref().ok_or_else(|| {
            SdkError::not_ready("Transport not connected")
        })?;

        let mut stdin = stdin.lock().await;
        stdin.write_all(data.as_bytes()).await.map_err(|e| {
            SdkError::connection(format!("Failed to write to stdin: {}", e))
        })?;
        stdin.flush().await.map_err(|e| {
            SdkError::connection(format!("Failed to flush stdin: {}", e))
        })?;

        Ok(())
    }

    async fn end_input(&self) -> Result<()> {
        // Dropping stdin will close it
        // For now, we just don't write anymore
        debug!("Input stream ended");
        Ok(())
    }

    async fn read_message(&mut self) -> Result<Option<serde_json::Value>> {
        let value = self.read_message_internal().await?;

        // Log assistant text responses to GUI
        if let Some(ref v) = value {
            if let Some(msg_type) = v.get("type").and_then(|t| t.as_str()) {
                if msg_type == "assistant" {
                    if let Some(content) = v.get("message").and_then(|m| m.get("content")).and_then(|c| c.as_array()) {
                        for block in content {
                            if let Some(text) = block.get("text").and_then(|t| t.as_str()) {
                                gui_log("RESPONSE", text);
                            }
                        }
                    }
                } else if msg_type == "result" {
                    if let Some(cost) = v.get("cost_usd").and_then(|c| c.as_f64()) {
                        gui_log("INFO", &format!("Cost: ${:.4}", cost));
                    }
                }
            }
        }

        Ok(value)
    }

    async fn close(&mut self) -> Result<()> {
        self.ready = false;

        // Drop stdin to signal EOF
        self.stdin.take();

        // Wait for process to finish
        if let Some(mut process) = self.process.take() {
            let _ = process.wait().await;
        }

        self.stdout_reader.take();
        debug!("Transport closed");
        Ok(())
    }

    fn is_ready(&self) -> bool {
        self.ready
    }
}

/// Find the Claude Code CLI binary.
pub fn find_cli() -> Result<PathBuf> {
    // Check common Unix locations FIRST
    let unix_locations = [
        Some(PathBuf::from("/usr/local/bin/claude")),
        dirs::home_dir().map(|h| h.join(".npm-global/bin/claude")),
        dirs::home_dir().map(|h| h.join(".local/bin/claude")),
        dirs::home_dir().map(|h| h.join("node_modules/.bin/claude")),
        dirs::home_dir().map(|h| h.join(".yarn/bin/claude")),
        dirs::home_dir().map(|h| h.join(".claude/local/claude")),
    ];

    for location in unix_locations.iter().flatten() {
        if location.exists() && location.is_file() {
            return Ok(location.clone());
        }
    }

    // Fall back to PATH lookup
    if let Ok(path) = which::which("claude") {
        return Ok(path);
    }

    // Windows-specific locations
    #[cfg(windows)]
    {
        let win_locations = [
            dirs::home_dir().map(|h| h.join("AppData/Roaming/npm/claude.cmd")),
            dirs::home_dir().map(|h| h.join("AppData/Local/Programs/claude/claude.exe")),
        ];

        for location in win_locations.iter().flatten() {
            if location.exists() && location.is_file() {
                return Ok(location.clone());
            }
        }
    }

    Err(SdkError::cli_not_found(
        "Claude Code not found. Install with:\n  \
         npm install -g @anthropic-ai/claude-code\n\n\
         If already installed locally, try:\n  \
         export PATH=\"$HOME/node_modules/.bin:$PATH\"\n\n\
         Or provide the path via ClaudeAgentOptions:\n  \
         ClaudeAgentOptions::new().with_cli_path(\"/path/to/claude\")"
    ))
}

/// Check Claude Code version.
async fn check_claude_version(cli_path: &PathBuf) -> Result<()> {
    let cli_path_str = cli_path.to_string_lossy();

    // Build command - handle .cmd/.bat files on Windows
    let output_future = if cli_path_str.ends_with(".cmd") || cli_path_str.ends_with(".bat") {
        Command::new("cmd.exe")
            .args(["/c", &cli_path_str, "-v"])
            .output()
    } else {
        Command::new(cli_path).arg("-v").output()
    };

    let output = tokio::time::timeout(
        std::time::Duration::from_secs(2),
        output_future,
    )
    .await
    .map_err(|_| SdkError::timeout("Version check timed out"))?
    .map_err(|e| SdkError::connection(format!("Failed to check version: {}", e)))?;

    let version_str = String::from_utf8_lossy(&output.stdout);
    let version_str = version_str.trim();

    // Parse version
    let re = regex::Regex::new(r"^(\d+)\.(\d+)\.(\d+)").ok();
    if let Some(captures) = re.and_then(|r| r.captures(version_str)) {
        let major: u32 = captures.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        let minor: u32 = captures.get(2).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        let patch: u32 = captures.get(3).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);

        let min_parts: Vec<u32> = MINIMUM_CLAUDE_CODE_VERSION
            .split('.')
            .filter_map(|s| s.parse().ok())
            .collect();

        if min_parts.len() >= 3 {
            let version = (major, minor, patch);
            let min_version = (min_parts[0], min_parts[1], min_parts[2]);

            if version < min_version {
                warn!(
                    "Claude Code version {} is unsupported. Minimum required: {}",
                    version_str, MINIMUM_CLAUDE_CODE_VERSION
                );
            }
        }
    }

    Ok(())
}
