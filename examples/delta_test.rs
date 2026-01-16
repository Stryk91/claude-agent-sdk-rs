//! Test delta streaming
use claude_agent_sdk::{query_stream_deltas, ClaudeAgentOptions, StreamingEvent};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = ClaudeAgentOptions::new()
        .with_model("claude-sonnet-4-20250514")
        .with_max_turns(1)
        .bypass_permissions();

    println!("Starting delta stream test...");

    let mut rx = query_stream_deltas("Count from 1 to 20, each number on its own line.", options)?;

    let mut event_count = 0;
    while let Some(event) = rx.recv().await {
        event_count += 1;
        println!("[EVENT {}] {:?}", event_count, std::mem::discriminant(&event));

        match &event {
            StreamingEvent::ContentBlockDelta { delta, index } => {
                println!("  -> Delta at index {}: {:?}", index, delta);
                if let Some(text) = delta.as_text() {
                    print!("TEXT: {}", text);
                    use std::io::Write;
                    std::io::stdout().flush()?;
                }
            }
            StreamingEvent::MessageStart { message } => {
                println!("  -> START: model={}", message.model);
            }
            StreamingEvent::ContentBlockStart { index, content_block } => {
                println!("  -> BLOCK START {}: type={}", index, content_block.block_type);
            }
            StreamingEvent::ContentBlockStop { index } => {
                println!("  -> BLOCK STOP {}", index);
            }
            StreamingEvent::MessageStop => {
                println!("  -> MESSAGE STOP");
            }
            StreamingEvent::MessageDelta { delta, .. } => {
                println!("  -> MSG DELTA: stop_reason={:?}", delta.stop_reason);
            }
            StreamingEvent::Error { error } => {
                println!("  -> ERROR: {}", error.message);
            }
            StreamingEvent::Ping => {
                println!("  -> PING");
            }
        }
    }

    println!("\nTotal events: {}", event_count);
    Ok(())
}
