//! Type definitions for the Claude Agent SDK.
//!
//! This module contains all the data structures used by the SDK,
//! matching the Python SDK's type definitions.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

// ============================================================================
// Permission Types
// ============================================================================

/// Permission mode for tool execution.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PermissionMode {
    Default,
    AcceptEdits,
    Plan,
    BypassPermissions,
}

impl Default for PermissionMode {
    fn default() -> Self {
        Self::Default
    }
}

/// Permission behavior for tool rules.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PermissionBehavior {
    Allow,
    Deny,
    Ask,
}

/// Destination for permission updates.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PermissionUpdateDestination {
    UserSettings,
    ProjectSettings,
    LocalSettings,
    Session,
}

/// Permission rule value.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRuleValue {
    pub tool_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_content: Option<String>,
}

/// Type of permission update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PermissionUpdateType {
    AddRules,
    ReplaceRules,
    RemoveRules,
    SetMode,
    AddDirectories,
    RemoveDirectories,
}

/// Permission update configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionUpdate {
    #[serde(rename = "type")]
    pub update_type: PermissionUpdateType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules: Option<Vec<PermissionRuleValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub behavior: Option<PermissionBehavior>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<PermissionMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub directories: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination: Option<PermissionUpdateDestination>,
}

// ============================================================================
// Hook Types
// ============================================================================

/// Hook event types supported by the SDK.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum HookEvent {
    PreToolUse,
    PostToolUse,
    UserPromptSubmit,
    Stop,
    SubagentStop,
    PreCompact,
}

/// Base fields present in hook inputs.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct BaseHookInput {
    pub session_id: String,
    pub transcript_path: String,
    pub cwd: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_mode: Option<String>,
}

/// Input data for PreToolUse hook events.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct PreToolUseHookInput {
    #[serde(flatten)]
    pub base: BaseHookInput,
    pub hook_event_name: String,
    pub tool_name: String,
    pub tool_input: serde_json::Value,
}

/// Input data for PostToolUse hook events.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct PostToolUseHookInput {
    #[serde(flatten)]
    pub base: BaseHookInput,
    pub hook_event_name: String,
    pub tool_name: String,
    pub tool_input: serde_json::Value,
    pub tool_response: serde_json::Value,
}

/// Hook JSON output.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HookOutput {
    /// Whether to continue (use "continue" in JSON, not "continue_")
    #[serde(rename = "continue", skip_serializing_if = "Option::is_none")]
    pub continue_execution: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suppress_output: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decision: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hook_specific_output: Option<serde_json::Value>,
}

// ============================================================================
// MCP Server Types
// ============================================================================

/// MCP stdio server configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpStdioServerConfig {
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub server_type: Option<String>,
    pub command: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env: Option<HashMap<String, String>>,
}

/// MCP SSE server configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpSseServerConfig {
    #[serde(rename = "type")]
    pub server_type: String,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<HashMap<String, String>>,
}

/// MCP HTTP server configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpHttpServerConfig {
    #[serde(rename = "type")]
    pub server_type: String,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<HashMap<String, String>>,
}

/// MCP server configuration variants.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpServerConfig {
    Stdio(McpStdioServerConfig),
    Sse(McpSseServerConfig),
    Http(McpHttpServerConfig),
}

// ============================================================================
// Content Block Types
// ============================================================================

/// Text content block.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextBlock {
    pub text: String,
}

/// Thinking content block.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThinkingBlock {
    pub thinking: String,
    pub signature: String,
}

/// Tool use content block.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolUseBlock {
    pub id: String,
    pub name: String,
    pub input: serde_json::Value,
}

/// Tool result content block.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResultBlock {
    pub tool_use_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_error: Option<bool>,
}

/// Content block variants.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentBlock {
    Text(TextBlock),
    Thinking(ThinkingBlock),
    ToolUse(ToolUseBlock),
    ToolResult(ToolResultBlock),
}

// ============================================================================
// Message Types
// ============================================================================

/// User message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserMessage {
    pub content: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uuid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_tool_use_id: Option<String>,
}

/// Assistant message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantMessage {
    pub content: Vec<ContentBlock>,
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_tool_use_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// System message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMessage {
    pub subtype: String,
    pub data: serde_json::Value,
}

/// Result message with cost and usage information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultMessage {
    pub subtype: String,
    pub duration_ms: i64,
    pub duration_api_ms: i64,
    pub is_error: bool,
    pub num_turns: i32,
    pub session_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_cost_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub structured_output: Option<serde_json::Value>,
}

/// Stream event for partial message updates.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamEvent {
    pub uuid: String,
    pub session_id: String,
    pub event: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_tool_use_id: Option<String>,
}

/// SDK message variants.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Message {
    User(UserMessage),
    Assistant(AssistantMessage),
    System(SystemMessage),
    Result(ResultMessage),
    StreamEvent(StreamEvent),
}

// ============================================================================
// SSE Streaming Types (Anthropic-compatible)
// ============================================================================

/// Usage information for streaming messages.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Usage {
    #[serde(default)]
    pub input_tokens: u32,
    #[serde(default)]
    pub output_tokens: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_creation_input_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_read_input_tokens: Option<u32>,
}

/// Partial message for message_start events.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartialMessage {
    pub id: String,
    #[serde(rename = "type")]
    pub message_type: String,
    pub role: String,
    #[serde(default)]
    pub content: Vec<ContentBlock>,
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_sequence: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<Usage>,
}

impl From<AssistantMessage> for PartialMessage {
    fn from(msg: AssistantMessage) -> Self {
        Self {
            id: String::new(),
            message_type: "message".to_string(),
            role: "assistant".to_string(),
            content: msg.content,
            model: msg.model,
            stop_reason: None,
            stop_sequence: None,
            usage: None,
        }
    }
}

/// Message delta for message_delta events.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MessageDelta {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_sequence: Option<String>,
}

/// Content block start information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentBlockStart {
    #[serde(rename = "type")]
    pub block_type: String,
    #[serde(default)]
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<serde_json::Value>,
}

/// Content block delta variants.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentBlockDelta {
    /// Text delta - incremental text content.
    TextDelta { text: String },
    /// Input JSON delta - incremental tool input.
    InputJsonDelta { partial_json: String },
    /// Thinking delta - incremental thinking content.
    ThinkingDelta { thinking: String },
    /// Signature delta - incremental signature content.
    SignatureDelta { signature: String },
}

impl ContentBlockDelta {
    /// Extract text content if this is a text delta.
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::TextDelta { text } => Some(text),
            _ => None,
        }
    }

    /// Extract thinking content if this is a thinking delta.
    pub fn as_thinking(&self) -> Option<&str> {
        match self {
            Self::ThinkingDelta { thinking } => Some(thinking),
            _ => None,
        }
    }
}

/// Stream error information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamError {
    #[serde(rename = "type")]
    pub error_type: String,
    pub message: String,
}

/// SSE-style streaming events matching Anthropic API.
///
/// These events are emitted when using `--include-partial-messages` flag
/// with Claude CLI, enabling real-time character-by-character streaming.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StreamingEvent {
    /// Message lifecycle start - contains initial message metadata.
    MessageStart {
        message: PartialMessage,
    },
    /// Message delta - contains stop reason when message completes.
    MessageDelta {
        delta: MessageDelta,
        #[serde(skip_serializing_if = "Option::is_none")]
        usage: Option<Usage>,
    },
    /// Message complete.
    MessageStop,

    /// Content block lifecycle start.
    ContentBlockStart {
        index: usize,
        content_block: ContentBlockStart,
    },
    /// Content block delta - incremental content updates.
    ContentBlockDelta {
        index: usize,
        delta: ContentBlockDelta,
    },
    /// Content block complete.
    ContentBlockStop {
        index: usize,
    },

    /// Server ping for connection keepalive.
    Ping,
    /// Error event.
    Error {
        error: StreamError,
    },
}

impl StreamingEvent {
    /// Check if this is a terminal event (message_stop or error).
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::MessageStop | Self::Error { .. })
    }

    /// Extract text delta content if this is a content_block_delta with text.
    pub fn as_text_delta(&self) -> Option<&str> {
        match self {
            Self::ContentBlockDelta { delta, .. } => delta.as_text(),
            _ => None,
        }
    }
}

// ============================================================================
// Stream Accumulator
// ============================================================================

/// Partial content block being accumulated.
#[derive(Debug, Clone, Default)]
struct PartialBlock {
    index: usize,
    block_type: String,
    text_buffer: String,
    json_buffer: String,
    thinking_buffer: String,
    signature: Option<String>,
    tool_id: Option<String>,
    tool_name: Option<String>,
    complete: bool,
}

/// Accumulates streaming deltas into complete content blocks.
///
/// Use this to reassemble character-by-character streaming events
/// into complete messages for processing.
///
/// # Example
/// ```ignore
/// let mut acc = StreamAccumulator::new();
/// while let Some(event) = rx.recv().await {
///     acc.apply(&event);
///     // Display current text in real-time
///     println!("{}", acc.current_text());
/// }
/// let final_message = acc.finalize();
/// ```
#[derive(Debug, Clone, Default)]
pub struct StreamAccumulator {
    blocks: Vec<PartialBlock>,
    message_id: Option<String>,
    model: Option<String>,
    stop_reason: Option<String>,
    usage: Option<Usage>,
}

impl StreamAccumulator {
    /// Create a new empty accumulator.
    pub fn new() -> Self {
        Self::default()
    }

    /// Apply a streaming event to update accumulated state.
    pub fn apply(&mut self, event: &StreamingEvent) {
        match event {
            StreamingEvent::MessageStart { message } => {
                self.message_id = Some(message.id.clone());
                self.model = Some(message.model.clone());
                self.usage = message.usage.clone();
            }
            StreamingEvent::MessageDelta { delta, usage } => {
                self.stop_reason = delta.stop_reason.clone();
                if let Some(u) = usage {
                    self.usage = Some(u.clone());
                }
            }
            StreamingEvent::ContentBlockStart { index, content_block } => {
                // Ensure we have enough blocks
                while self.blocks.len() <= *index {
                    self.blocks.push(PartialBlock::default());
                }
                let block = &mut self.blocks[*index];
                block.index = *index;
                block.block_type = content_block.block_type.clone();
                block.text_buffer = content_block.text.clone();
                block.tool_id = content_block.id.clone();
                block.tool_name = content_block.name.clone();
            }
            StreamingEvent::ContentBlockDelta { index, delta } => {
                if *index < self.blocks.len() {
                    let block = &mut self.blocks[*index];
                    match delta {
                        ContentBlockDelta::TextDelta { text } => {
                            block.text_buffer.push_str(text);
                        }
                        ContentBlockDelta::InputJsonDelta { partial_json } => {
                            block.json_buffer.push_str(partial_json);
                        }
                        ContentBlockDelta::ThinkingDelta { thinking } => {
                            block.thinking_buffer.push_str(thinking);
                        }
                        ContentBlockDelta::SignatureDelta { signature } => {
                            block.signature = Some(signature.clone());
                        }
                    }
                }
            }
            StreamingEvent::ContentBlockStop { index } => {
                if *index < self.blocks.len() {
                    self.blocks[*index].complete = true;
                }
            }
            StreamingEvent::MessageStop | StreamingEvent::Ping | StreamingEvent::Error { .. } => {}
        }
    }

    /// Get the current accumulated text (for real-time display).
    pub fn current_text(&self) -> String {
        self.blocks
            .iter()
            .filter(|b| b.block_type == "text")
            .map(|b| b.text_buffer.as_str())
            .collect::<Vec<_>>()
            .join("")
    }

    /// Get the current accumulated thinking text.
    pub fn current_thinking(&self) -> String {
        self.blocks
            .iter()
            .filter(|b| b.block_type == "thinking")
            .map(|b| b.thinking_buffer.as_str())
            .collect::<Vec<_>>()
            .join("")
    }

    /// Check if the message is complete.
    pub fn is_complete(&self) -> bool {
        self.stop_reason.is_some()
    }

    /// Finalize and build a complete AssistantMessage.
    pub fn finalize(self) -> AssistantMessage {
        let content = self
            .blocks
            .into_iter()
            .filter_map(|block| {
                match block.block_type.as_str() {
                    "text" => Some(ContentBlock::Text(TextBlock {
                        text: block.text_buffer,
                    })),
                    "thinking" => Some(ContentBlock::Thinking(ThinkingBlock {
                        thinking: block.thinking_buffer,
                        signature: block.signature.unwrap_or_default(),
                    })),
                    "tool_use" => {
                        // Parse accumulated JSON
                        let input = serde_json::from_str(&block.json_buffer)
                            .unwrap_or(serde_json::Value::Object(Default::default()));
                        Some(ContentBlock::ToolUse(ToolUseBlock {
                            id: block.tool_id.unwrap_or_default(),
                            name: block.tool_name.unwrap_or_default(),
                            input,
                        }))
                    }
                    _ => None,
                }
            })
            .collect();

        AssistantMessage {
            content,
            model: self.model.unwrap_or_default(),
            parent_tool_use_id: None,
            error: None,
        }
    }
}

// ============================================================================
// Agent Options
// ============================================================================

/// System prompt preset configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemPromptPreset {
    #[serde(rename = "type")]
    pub preset_type: String,
    pub preset: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub append: Option<String>,
}

/// System prompt configuration - either a string or a preset.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SystemPrompt {
    Text(String),
    Preset(SystemPromptPreset),
}

/// Tools configuration - either a list or a preset.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ToolsConfig {
    List(Vec<String>),
    Preset { preset: String },
}

/// Agent definition for custom agents.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentDefinition {
    pub description: String,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// Sandbox network configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SandboxNetworkConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_unix_sockets: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_all_unix_sockets: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_local_binding: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_proxy_port: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub socks_proxy_port: Option<u16>,
}

/// Sandbox settings configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SandboxSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_allow_bash_if_sandboxed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded_commands: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_unsandboxed_commands: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<SandboxNetworkConfig>,
}

/// SDK plugin configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SdkPluginConfig {
    #[serde(rename = "type")]
    pub plugin_type: String,
    pub path: String,
}

/// Main options for Claude Agent queries.
#[derive(Debug, Clone, Default)]
pub struct ClaudeAgentOptions {
    /// Tools configuration
    pub tools: Option<ToolsConfig>,
    /// List of explicitly allowed tools
    pub allowed_tools: Vec<String>,
    /// System prompt configuration
    pub system_prompt: Option<SystemPrompt>,
    /// MCP server configurations
    pub mcp_servers: HashMap<String, McpServerConfig>,
    /// Permission mode for tool execution
    pub permission_mode: Option<PermissionMode>,
    /// Continue from previous conversation
    pub continue_conversation: bool,
    /// Resume a specific session
    pub resume: Option<String>,
    /// Maximum number of turns
    pub max_turns: Option<u32>,
    /// Maximum budget in USD
    pub max_budget_usd: Option<f64>,
    /// List of disallowed tools
    pub disallowed_tools: Vec<String>,
    /// Model to use
    pub model: Option<String>,
    /// Fallback model if primary fails
    pub fallback_model: Option<String>,
    /// Beta features to enable
    pub betas: Vec<String>,
    /// Tool for permission prompts
    pub permission_prompt_tool_name: Option<String>,
    /// Working directory
    pub cwd: Option<PathBuf>,
    /// Path to Claude CLI binary
    pub cli_path: Option<PathBuf>,
    /// Settings configuration
    pub settings: Option<String>,
    /// Additional directories to include
    pub add_dirs: Vec<PathBuf>,
    /// Environment variables
    pub env: HashMap<String, String>,
    /// Extra CLI arguments
    pub extra_args: HashMap<String, Option<String>>,
    /// Maximum buffer size for CLI stdout
    pub max_buffer_size: Option<usize>,
    /// Include partial messages in stream
    pub include_partial_messages: bool,
    /// Fork session on resume
    pub fork_session: bool,
    /// Agent definitions
    pub agents: Option<HashMap<String, AgentDefinition>>,
    /// Setting sources to load
    pub setting_sources: Option<Vec<String>>,
    /// Sandbox configuration
    pub sandbox: Option<SandboxSettings>,
    /// Plugin configurations
    pub plugins: Vec<SdkPluginConfig>,
    /// Maximum thinking tokens
    pub max_thinking_tokens: Option<u32>,
    /// Output format for structured outputs
    pub output_format: Option<serde_json::Value>,
    /// Enable file checkpointing
    pub enable_file_checkpointing: bool,
}

impl ClaudeAgentOptions {
    /// Create new options with defaults.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the model to use.
    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.model = Some(model.into());
        self
    }

    /// Set the system prompt.
    pub fn with_system_prompt(mut self, prompt: impl Into<String>) -> Self {
        self.system_prompt = Some(SystemPrompt::Text(prompt.into()));
        self
    }

    /// Set the working directory.
    pub fn with_cwd(mut self, cwd: impl Into<PathBuf>) -> Self {
        self.cwd = Some(cwd.into());
        self
    }

    /// Set the permission mode.
    pub fn with_permission_mode(mut self, mode: PermissionMode) -> Self {
        self.permission_mode = Some(mode);
        self
    }

    /// Set maximum turns.
    pub fn with_max_turns(mut self, turns: u32) -> Self {
        self.max_turns = Some(turns);
        self
    }

    /// Set the CLI path.
    pub fn with_cli_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.cli_path = Some(path.into());
        self
    }

    /// Set tools configuration. Use empty vec to disable all tools.
    pub fn with_tools(mut self, tools: Vec<String>) -> Self {
        self.tools = Some(ToolsConfig::List(tools));
        self
    }

    /// Add allowed tools.
    pub fn with_allowed_tools(mut self, tools: Vec<String>) -> Self {
        self.allowed_tools = tools;
        self
    }

    /// Add disallowed tools.
    pub fn with_disallowed_tools(mut self, tools: Vec<String>) -> Self {
        self.disallowed_tools = tools;
        self
    }

    /// Enable bypass permissions mode.
    pub fn bypass_permissions(mut self) -> Self {
        self.permission_mode = Some(PermissionMode::BypassPermissions);
        self
    }
}

// ============================================================================
// Control Protocol Types
// ============================================================================

/// Control request sent to CLI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControlRequest {
    #[serde(rename = "type")]
    pub request_type: String,
    pub request_id: String,
    pub request: serde_json::Value,
}

/// Control response from CLI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControlResponse {
    #[serde(rename = "type")]
    pub response_type: String,
    pub response: ControlResponseData,
}

/// Control response data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControlResponseData {
    pub subtype: String,
    pub request_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Permission result - allow.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionResultAllow {
    pub behavior: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_input: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_permissions: Option<Vec<PermissionUpdate>>,
}

/// Permission result - deny.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionResultDeny {
    pub behavior: String,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub interrupt: bool,
}

/// Permission result variants.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PermissionResult {
    Allow(PermissionResultAllow),
    Deny(PermissionResultDeny),
}

impl PermissionResult {
    /// Create an allow result.
    pub fn allow() -> Self {
        Self::Allow(PermissionResultAllow {
            behavior: "allow".to_string(),
            updated_input: None,
            updated_permissions: None,
        })
    }

    /// Create a deny result with message.
    pub fn deny(message: impl Into<String>) -> Self {
        Self::Deny(PermissionResultDeny {
            behavior: "deny".to_string(),
            message: message.into(),
            interrupt: false,
        })
    }

    /// Create a deny result that interrupts execution.
    pub fn deny_interrupt(message: impl Into<String>) -> Self {
        Self::Deny(PermissionResultDeny {
            behavior: "deny".to_string(),
            message: message.into(),
            interrupt: true,
        })
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_text_delta() {
        let json = r#"{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Hello"}}"#;
        let event: StreamingEvent = serde_json::from_str(json).unwrap();

        match event {
            StreamingEvent::ContentBlockDelta { index, delta } => {
                assert_eq!(index, 0);
                assert_eq!(delta.as_text(), Some("Hello"));
            }
            _ => panic!("Expected ContentBlockDelta"),
        }
    }

    #[test]
    fn test_parse_message_start() {
        let json = r#"{
            "type": "message_start",
            "message": {
                "id": "msg_123",
                "type": "message",
                "role": "assistant",
                "content": [],
                "model": "claude-sonnet-4-5"
            }
        }"#;
        let event: StreamingEvent = serde_json::from_str(json).unwrap();

        match event {
            StreamingEvent::MessageStart { message } => {
                assert_eq!(message.id, "msg_123");
                assert_eq!(message.model, "claude-sonnet-4-5");
                assert_eq!(message.role, "assistant");
            }
            _ => panic!("Expected MessageStart"),
        }
    }

    #[test]
    fn test_parse_message_stop() {
        let json = r#"{"type":"message_stop"}"#;
        let event: StreamingEvent = serde_json::from_str(json).unwrap();

        assert!(matches!(event, StreamingEvent::MessageStop));
        assert!(event.is_terminal());
    }

    #[test]
    fn test_parse_content_block_start() {
        let json = r#"{"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}"#;
        let event: StreamingEvent = serde_json::from_str(json).unwrap();

        match event {
            StreamingEvent::ContentBlockStart { index, content_block } => {
                assert_eq!(index, 0);
                assert_eq!(content_block.block_type, "text");
            }
            _ => panic!("Expected ContentBlockStart"),
        }
    }

    #[test]
    fn test_parse_error() {
        let json = r#"{"type":"error","error":{"type":"api_error","message":"Something went wrong"}}"#;
        let event: StreamingEvent = serde_json::from_str(json).unwrap();

        assert!(event.is_terminal());

        match event {
            StreamingEvent::Error { error } => {
                assert_eq!(error.error_type, "api_error");
                assert_eq!(error.message, "Something went wrong");
            }
            _ => panic!("Expected Error"),
        }
    }

    #[test]
    fn test_stream_accumulator_text() {
        let mut acc = StreamAccumulator::new();

        // Start message
        acc.apply(&StreamingEvent::MessageStart {
            message: PartialMessage {
                id: "msg_1".to_string(),
                message_type: "message".to_string(),
                role: "assistant".to_string(),
                content: vec![],
                model: "claude-sonnet-4-5".to_string(),
                stop_reason: None,
                stop_sequence: None,
                usage: None,
            },
        });

        // Start text block
        acc.apply(&StreamingEvent::ContentBlockStart {
            index: 0,
            content_block: ContentBlockStart {
                block_type: "text".to_string(),
                text: "".to_string(),
                id: None,
                name: None,
                input: None,
            },
        });

        // Deltas
        acc.apply(&StreamingEvent::ContentBlockDelta {
            index: 0,
            delta: ContentBlockDelta::TextDelta {
                text: "Hello".to_string(),
            },
        });
        acc.apply(&StreamingEvent::ContentBlockDelta {
            index: 0,
            delta: ContentBlockDelta::TextDelta {
                text: " World".to_string(),
            },
        });

        // Check current text
        assert_eq!(acc.current_text(), "Hello World");

        // Stop block
        acc.apply(&StreamingEvent::ContentBlockStop { index: 0 });

        // Message delta with stop reason
        acc.apply(&StreamingEvent::MessageDelta {
            delta: MessageDelta {
                stop_reason: Some("end_turn".to_string()),
                stop_sequence: None,
            },
            usage: None,
        });

        assert!(acc.is_complete());

        // Finalize
        let msg = acc.finalize();
        assert_eq!(msg.model, "claude-sonnet-4-5");
        assert_eq!(msg.content.len(), 1);

        match &msg.content[0] {
            ContentBlock::Text(t) => assert_eq!(t.text, "Hello World"),
            _ => panic!("Expected Text block"),
        }
    }

    #[test]
    fn test_content_block_delta_helpers() {
        let text_delta = ContentBlockDelta::TextDelta {
            text: "hello".to_string(),
        };
        assert_eq!(text_delta.as_text(), Some("hello"));
        assert_eq!(text_delta.as_thinking(), None);

        let thinking_delta = ContentBlockDelta::ThinkingDelta {
            thinking: "thinking...".to_string(),
        };
        assert_eq!(thinking_delta.as_text(), None);
        assert_eq!(thinking_delta.as_thinking(), Some("thinking..."));
    }

    #[test]
    fn test_streaming_event_as_text_delta() {
        let event = StreamingEvent::ContentBlockDelta {
            index: 0,
            delta: ContentBlockDelta::TextDelta {
                text: "test".to_string(),
            },
        };
        assert_eq!(event.as_text_delta(), Some("test"));

        let stop_event = StreamingEvent::MessageStop;
        assert_eq!(stop_event.as_text_delta(), None);
    }
}
