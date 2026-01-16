//! High-level client for interacting with Claude Code.
//!
//! Provides `ClaudeClient` for bidirectional, interactive conversations
//! and `query()` for simple one-shot queries.

use crate::errors::{Result, SdkError};
use crate::transport::{PromptInput, SubprocessTransport, Transport};
use crate::types::{
    AssistantMessage, ClaudeAgentOptions, Message, StreamAccumulator, StreamError, StreamingEvent,
};
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};
use tracing::{debug, error, info};

/// Client for bidirectional, interactive conversations with Claude Code.
///
/// This client provides full control over the conversation flow with support
/// for streaming, interrupts, and dynamic message sending.
///
/// # Example
///
/// ```no_run
/// use claude_agent_sdk::{ClaudeClient, ClaudeAgentOptions};
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let options = ClaudeAgentOptions::new()
///         .with_model("claude-sonnet-4-5")
///         .bypass_permissions();
///
///     let mut client = ClaudeClient::new(options)?;
///     client.connect().await?;
///
///     // Send a message
///     client.send_message("What is 2 + 2?").await?;
///
///     // Receive response
///     while let Some(msg) = client.receive_message().await? {
///         println!("{:?}", msg);
///     }
///
///     client.disconnect().await?;
///     Ok(())
/// }
/// ```
pub struct ClaudeClient {
    options: ClaudeAgentOptions,
    transport: Option<Arc<Mutex<SubprocessTransport>>>,
    connected: bool,
    session_id: String,
}

impl ClaudeClient {
    /// Create a new Claude client with the given options.
    pub fn new(options: ClaudeAgentOptions) -> Result<Self> {
        Ok(Self {
            options,
            transport: None,
            connected: false,
            session_id: "default".to_string(),
        })
    }

    /// Connect to Claude Code.
    pub async fn connect(&mut self) -> Result<()> {
        if self.connected {
            return Ok(());
        }

        let mut transport = SubprocessTransport::new(
            PromptInput::Streaming,
            self.options.clone(),
        )?;

        transport.connect().await?;
        self.transport = Some(Arc::new(Mutex::new(transport)));
        self.connected = true;

        info!("Claude client connected");
        Ok(())
    }

    /// Send a message to Claude.
    pub async fn send_message(&self, content: &str) -> Result<()> {
        let transport = self.transport.as_ref().ok_or_else(|| {
            SdkError::not_ready("Not connected. Call connect() first.")
        })?;

        let message = serde_json::json!({
            "type": "user",
            "message": {
                "role": "user",
                "content": content
            },
            "parent_tool_use_id": null,
            "session_id": self.session_id
        });

        let data = serde_json::to_string(&message).map_err(|e| {
            SdkError::json_decode("Failed to serialize message", e)
        })?;

        let transport = transport.lock().await;
        transport.write(&format!("{}\n", data)).await?;

        debug!("Sent message: {}", content);
        Ok(())
    }

    /// Receive the next message from Claude.
    pub async fn receive_message(&mut self) -> Result<Option<Message>> {
        let transport = self.transport.as_ref().ok_or_else(|| {
            SdkError::not_ready("Not connected. Call connect() first.")
        })?;

        let mut transport = transport.lock().await;

        loop {
            match transport.read_message().await? {
                Some(value) => {
                    // Skip control messages
                    let msg_type = value.get("type").and_then(|v| v.as_str());
                    if msg_type == Some("control_response") || msg_type == Some("control_request") {
                        continue;
                    }

                    // Parse message
                    match parse_message(&value) {
                        Ok(msg) => return Ok(Some(msg)),
                        Err(e) => {
                            debug!("Failed to parse message: {} - {:?}", e, value);
                            continue;
                        }
                    }
                }
                None => return Ok(None),
            }
        }
    }

    /// Receive messages until a result message is received.
    pub async fn receive_response(&mut self) -> Result<Vec<Message>> {
        let mut messages = Vec::new();

        while let Some(msg) = self.receive_message().await? {
            let is_result = matches!(&msg, Message::Result(_));
            messages.push(msg);

            if is_result {
                break;
            }
        }

        Ok(messages)
    }

    /// Send an interrupt signal.
    pub async fn interrupt(&self) -> Result<()> {
        // Send interrupt control request
        let request = serde_json::json!({
            "type": "control_request",
            "request_id": format!("req_{}", uuid::Uuid::new_v4()),
            "request": {
                "subtype": "interrupt"
            }
        });

        let transport = self.transport.as_ref().ok_or_else(|| {
            SdkError::not_ready("Not connected")
        })?;

        let transport = transport.lock().await;
        transport.write(&format!("{}\n", request.to_string())).await?;

        debug!("Sent interrupt signal");
        Ok(())
    }

    /// Set the permission mode.
    pub async fn set_permission_mode(&self, mode: &str) -> Result<()> {
        let request = serde_json::json!({
            "type": "control_request",
            "request_id": format!("req_{}", uuid::Uuid::new_v4()),
            "request": {
                "subtype": "set_permission_mode",
                "mode": mode
            }
        });

        let transport = self.transport.as_ref().ok_or_else(|| {
            SdkError::not_ready("Not connected")
        })?;

        let transport = transport.lock().await;
        transport.write(&format!("{}\n", request.to_string())).await?;

        debug!("Set permission mode to: {}", mode);
        Ok(())
    }

    /// Disconnect from Claude Code.
    pub async fn disconnect(&mut self) -> Result<()> {
        if let Some(transport) = self.transport.take() {
            let mut transport = transport.lock().await;
            transport.close().await?;
        }

        self.connected = false;
        info!("Claude client disconnected");
        Ok(())
    }

    /// Check if the client is connected.
    pub fn is_connected(&self) -> bool {
        self.connected
    }
}

/// One-shot query to Claude Code.
///
/// This is the simplest way to interact with Claude for single queries
/// that don't require bidirectional communication.
///
/// # Example
///
/// ```no_run
/// use claude_agent_sdk::{query, ClaudeAgentOptions};
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let options = ClaudeAgentOptions::new()
///         .with_model("claude-sonnet-4-5")
///         .bypass_permissions();
///
///     let messages = query("What is the capital of France?", options).await?;
///
///     for msg in messages {
///         println!("{:?}", msg);
///     }
///
///     Ok(())
/// }
/// ```
pub async fn query(prompt: &str, options: ClaudeAgentOptions) -> Result<Vec<Message>> {
    let mut transport = SubprocessTransport::new(
        PromptInput::Single(prompt.to_string()),
        options,
    )?;

    transport.connect().await?;

    let mut messages = Vec::new();

    loop {
        match transport.read_message().await? {
            Some(value) => {
                // Skip control messages
                let msg_type = value.get("type").and_then(|v| v.as_str());
                if msg_type == Some("control_response") || msg_type == Some("control_request") {
                    continue;
                }

                match parse_message(&value) {
                    Ok(msg) => {
                        let is_result = matches!(&msg, Message::Result(_));
                        messages.push(msg);

                        if is_result {
                            break;
                        }
                    }
                    Err(e) => {
                        debug!("Failed to parse message: {}", e);
                    }
                }
            }
            None => break,
        }
    }

    transport.close().await?;
    Ok(messages)
}

/// Parse a JSON value into a Message.
fn parse_message(value: &serde_json::Value) -> Result<Message> {
    let msg_type = value.get("type").and_then(|v| v.as_str()).unwrap_or("");

    match msg_type {
        "user" => {
            let msg: crate::types::UserMessage = serde_json::from_value(
                value.get("message").cloned().unwrap_or_default()
            ).map_err(|e| SdkError::json_decode("Failed to parse UserMessage", e))?;
            Ok(Message::User(msg))
        }
        "assistant" => {
            // The actual message content is nested under "message"
            let inner = value.get("message").cloned().unwrap_or(value.clone());
            let msg: crate::types::AssistantMessage = serde_json::from_value(inner)
                .map_err(|e| SdkError::json_decode("Failed to parse AssistantMessage", e))?;
            Ok(Message::Assistant(msg))
        }
        "system" => {
            let msg: crate::types::SystemMessage = serde_json::from_value(value.clone())
                .map_err(|e| SdkError::json_decode("Failed to parse SystemMessage", e))?;
            Ok(Message::System(msg))
        }
        "result" => {
            let msg: crate::types::ResultMessage = serde_json::from_value(value.clone())
                .map_err(|e| SdkError::json_decode("Failed to parse ResultMessage", e))?;
            Ok(Message::Result(msg))
        }
        "stream_event" => {
            let msg: crate::types::StreamEvent = serde_json::from_value(value.clone())
                .map_err(|e| SdkError::json_decode("Failed to parse StreamEvent", e))?;
            Ok(Message::StreamEvent(msg))
        }
        _ => {
            // Try to parse as generic system message
            let msg = crate::types::SystemMessage {
                subtype: msg_type.to_string(),
                data: value.clone(),
            };
            Ok(Message::System(msg))
        }
    }
}

/// Stream query results as they arrive from Claude CLI.
/// Returns a channel receiver that yields messages in real-time.
pub fn query_stream(
    prompt: &str,
    options: ClaudeAgentOptions,
) -> Result<mpsc::Receiver<Message>> {
    let (tx, rx) = mpsc::channel(100);
    let prompt = prompt.to_string();

    tokio::spawn(async move {
        let mut transport = match SubprocessTransport::new(
            PromptInput::Single(prompt),
            options,
        ) {
            Ok(t) => t,
            Err(e) => {
                error!("Transport creation failed: {}", e);
                return;
            }
        };

        if let Err(e) = transport.connect().await {
            error!("Transport connect failed: {}", e);
            return;
        }

        loop {
            match transport.read_message().await {
                Ok(Some(value)) => {
                    // Skip control messages
                    let msg_type = value.get("type").and_then(|v| v.as_str());
                    if msg_type == Some("control_response") || msg_type == Some("control_request") {
                        continue;
                    }

                    match parse_message(&value) {
                        Ok(msg) => {
                            let is_result = matches!(&msg, Message::Result(_));
                            if tx.send(msg).await.is_err() {
                                break; // Receiver dropped
                            }
                            if is_result {
                                break;
                            }
                        }
                        Err(e) => {
                            debug!("Failed to parse message: {}", e);
                        }
                    }
                }
                Ok(None) => break,
                Err(e) => {
                    error!("Read message error: {}", e);
                    break;
                }
            }
        }
    });

    Ok(rx)
}

/// Stream query with delta events for real-time UI updates.
///
/// This enables character-by-character streaming by using the
/// `--include-partial-messages` flag with Claude CLI.
///
/// # Example
///
/// ```no_run
/// use claude_agent_sdk::{query_stream_deltas, ClaudeAgentOptions, StreamingEvent};
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let options = ClaudeAgentOptions::new()
///         .with_model("claude-sonnet-4-5")
///         .bypass_permissions();
///
///     let mut rx = query_stream_deltas("Say hello", options)?;
///
///     while let Some(event) = rx.recv().await {
///         match event {
///             StreamingEvent::ContentBlockDelta { delta, .. } => {
///                 if let Some(text) = delta.as_text() {
///                     print!("{}", text); // Character-by-character
///                 }
///             }
///             StreamingEvent::MessageStop => break,
///             _ => {}
///         }
///     }
///
///     Ok(())
/// }
/// ```
pub fn query_stream_deltas(
    prompt: &str,
    mut options: ClaudeAgentOptions,
) -> Result<mpsc::Receiver<StreamingEvent>> {
    let (tx, rx) = mpsc::channel(100);
    let prompt = prompt.to_string();

    // Enable partial messages for delta streaming
    options.include_partial_messages = true;

    tokio::spawn(async move {
        let mut transport = match SubprocessTransport::new(
            PromptInput::Single(prompt),
            options,
        ) {
            Ok(t) => t,
            Err(e) => {
                error!("Transport creation failed: {}", e);
                let _ = tx
                    .send(StreamingEvent::Error {
                        error: StreamError {
                            error_type: "transport_error".to_string(),
                            message: e.to_string(),
                        },
                    })
                    .await;
                return;
            }
        };

        if let Err(e) = transport.connect().await {
            error!("Transport connect failed: {}", e);
            let _ = tx
                .send(StreamingEvent::Error {
                    error: StreamError {
                        error_type: "connection_error".to_string(),
                        message: e.to_string(),
                    },
                })
                .await;
            return;
        }

        loop {
            match transport.read_streaming_event().await {
                Ok(Some(event)) => {
                    let is_terminal = event.is_terminal();
                    if tx.send(event).await.is_err() {
                        break; // Receiver dropped
                    }
                    if is_terminal {
                        break;
                    }
                }
                Ok(None) => {
                    // EOF - send message_stop
                    let _ = tx.send(StreamingEvent::MessageStop).await;
                    break;
                }
                Err(e) => {
                    error!("Read streaming event error: {}", e);
                    let _ = tx
                        .send(StreamingEvent::Error {
                            error: StreamError {
                                error_type: "read_error".to_string(),
                                message: e.to_string(),
                            },
                        })
                        .await;
                    break;
                }
            }
        }
    });

    Ok(rx)
}

/// Stream deltas with automatic accumulation.
///
/// Returns both the event stream and an accumulator that automatically
/// builds up the complete message from delta events. Useful when you need
/// both real-time display and the final complete message.
///
/// # Example
///
/// ```no_run
/// use claude_agent_sdk::{query_stream_with_accumulator, ClaudeAgentOptions};
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let options = ClaudeAgentOptions::new()
///         .with_model("claude-sonnet-4-5")
///         .bypass_permissions();
///
///     let (mut rx, accumulator) = query_stream_with_accumulator("Explain Rust", options)?;
///
///     while let Some(event) = rx.recv().await {
///         // Real-time: print current accumulated text
///         println!("\r{}", accumulator.lock().await.current_text());
///     }
///
///     // Get final complete message
///     let acc = accumulator.lock().await;
///     let final_message = acc.clone().finalize();
///     println!("\n\nFinal: {:?}", final_message);
///
///     Ok(())
/// }
/// ```
pub fn query_stream_with_accumulator(
    prompt: &str,
    options: ClaudeAgentOptions,
) -> Result<(mpsc::Receiver<StreamingEvent>, Arc<Mutex<StreamAccumulator>>)> {
    let accumulator = Arc::new(Mutex::new(StreamAccumulator::new()));
    let acc_clone = accumulator.clone();

    let rx = query_stream_deltas(prompt, options)?;
    let (tx_out, rx_out) = mpsc::channel(100);

    tokio::spawn(async move {
        let mut rx = rx;
        while let Some(event) = rx.recv().await {
            // Update accumulator
            acc_clone.lock().await.apply(&event);
            // Forward event
            if tx_out.send(event).await.is_err() {
                break;
            }
        }
    });

    Ok((rx_out, accumulator))
}

/// One-shot query with delta streaming, returning the final AssistantMessage.
///
/// This is a convenience function that handles streaming internally and
/// returns just the final assembled message. Useful when you want the
/// benefits of streaming (faster first token) but only need the complete
/// response.
///
/// # Example
///
/// ```no_run
/// use claude_agent_sdk::{query_deltas, ClaudeAgentOptions};
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let options = ClaudeAgentOptions::new()
///         .with_model("claude-sonnet-4-5")
///         .bypass_permissions();
///
///     let message = query_deltas("What is 2+2?", options).await?;
///     for block in &message.content {
///         println!("{:?}", block);
///     }
///
///     Ok(())
/// }
/// ```
pub async fn query_deltas(
    prompt: &str,
    options: ClaudeAgentOptions,
) -> Result<AssistantMessage> {
    let (mut rx, accumulator) = query_stream_with_accumulator(prompt, options)?;

    // Drain the stream
    while rx.recv().await.is_some() {}

    // Finalize and return
    let acc = Arc::try_unwrap(accumulator)
        .map_err(|_| SdkError::internal("Failed to unwrap accumulator"))?
        .into_inner();

    Ok(acc.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_creation() {
        let options = ClaudeAgentOptions::new()
            .with_model("claude-sonnet-4-5");

        let client = ClaudeClient::new(options);
        assert!(client.is_ok());
    }

    #[test]
    fn test_options_builder() {
        let options = ClaudeAgentOptions::new()
            .with_model("claude-opus-4")
            .with_system_prompt("You are a helpful assistant")
            .with_max_turns(10)
            .bypass_permissions();

        assert_eq!(options.model, Some("claude-opus-4".to_string()));
        assert!(matches!(
            options.permission_mode,
            Some(crate::types::PermissionMode::BypassPermissions)
        ));
    }
}
