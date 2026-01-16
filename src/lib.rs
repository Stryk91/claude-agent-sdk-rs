//! # Claude Agent SDK for Rust
//!
//! Unofficial Rust port of the Claude Agent SDK.
//!
//! This crate provides a Rust interface to Claude Code, allowing you to build
//! AI agents that can read files, run commands, search the web, and more.
//!
//! ## Quick Start
//!
//! ```no_run
//! use claude_agent_sdk::{query, ClaudeAgentOptions};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let options = ClaudeAgentOptions::new()
//!         .with_model("claude-sonnet-4-5")
//!         .bypass_permissions();
//!
//!     let messages = query("What is 2 + 2?", options).await?;
//!
//!     for msg in messages {
//!         match msg {
//!             claude_agent_sdk::Message::Assistant(m) => {
//!                 for block in m.content {
//!                     if let claude_agent_sdk::ContentBlock::Text(t) = block {
//!                         println!("{}", t.text);
//!                     }
//!                 }
//!             }
//!             claude_agent_sdk::Message::Result(r) => {
//!                 println!("Cost: ${:.4}", r.total_cost_usd.unwrap_or(0.0));
//!             }
//!             _ => {}
//!         }
//!     }
//!
//!     Ok(())
//! }
//! ```
//!
//! ## Using ClaudeClient for Interactive Sessions
//!
//! ```no_run
//! use claude_agent_sdk::{ClaudeClient, ClaudeAgentOptions};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let options = ClaudeAgentOptions::new()
//!         .with_model("claude-sonnet-4-5")
//!         .bypass_permissions();
//!
//!     let mut client = ClaudeClient::new(options)?;
//!     client.connect().await?;
//!
//!     // Interactive conversation
//!     client.send_message("Hello, Claude!").await?;
//!     let response = client.receive_response().await?;
//!
//!     client.send_message("What did I just say?").await?;
//!     let response = client.receive_response().await?;
//!
//!     client.disconnect().await?;
//!     Ok(())
//! }
//! ```
//!
//! ## Features
//!
//! - **One-shot queries**: Use `query()` for simple, stateless interactions
//! - **Interactive sessions**: Use `ClaudeClient` for multi-turn conversations
//! - **Full type safety**: All Claude API types are strongly typed
//! - **Async/await**: Built on tokio for async runtime
//! - **Permission control**: Configure how Claude interacts with your system
//!
//! ## Requirements
//!
//! - Rust 1.75 or later
//! - Claude Code CLI (`npm install -g @anthropic-ai/claude-code`)
//! - `ANTHROPIC_API_KEY` environment variable set

pub mod client;
pub mod errors;
pub mod transport;
pub mod types;

// Re-export main types for convenience
pub use client::{
    query, query_deltas, query_stream, query_stream_deltas, query_stream_with_accumulator,
    ClaudeClient,
};
pub use errors::{Result, SdkError};
pub use transport::{find_cli, parse_streaming_event, PromptInput, SubprocessTransport, Transport};
pub use types::{
    // Agent options
    AgentDefinition,
    ClaudeAgentOptions,

    // Content blocks
    ContentBlock,
    TextBlock,
    ThinkingBlock,
    ToolResultBlock,
    ToolUseBlock,

    // Messages
    AssistantMessage,
    Message,
    ResultMessage,
    StreamEvent,
    SystemMessage,
    UserMessage,

    // SSE Streaming (Anthropic-compatible)
    ContentBlockDelta,
    ContentBlockStart,
    MessageDelta,
    PartialMessage,
    StreamAccumulator,
    StreamError,
    StreamingEvent,
    Usage,

    // Permissions
    PermissionBehavior,
    PermissionMode,
    PermissionResult,
    PermissionUpdate,

    // Hooks
    HookEvent,
    HookOutput,

    // MCP
    McpServerConfig,
    McpStdioServerConfig,

    // System prompt
    SystemPrompt,
    SystemPromptPreset,
};

/// SDK version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
