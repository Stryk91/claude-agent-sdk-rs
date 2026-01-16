//! Interactive streaming example using ClaudeClient.
//!
//! Run with: cargo run --example streaming

use claude_agent_sdk::{ClaudeClient, ClaudeAgentOptions, ContentBlock, Message};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Configure the agent options
    let options = ClaudeAgentOptions::new()
        .with_model("claude-sonnet-4-5")
        .with_system_prompt("You are a helpful assistant. Be concise.")
        .bypass_permissions();

    println!("Connecting to Claude...\n");

    // Create client and connect
    let mut client = ClaudeClient::new(options)?;
    client.connect().await?;

    // First message
    println!("You: What is 2 + 2?");
    client.send_message("What is 2 + 2?").await?;

    let response = client.receive_response().await?;
    print_response(&response);

    // Follow-up message
    println!("\nYou: What about 3 + 3?");
    client.send_message("What about 3 + 3?").await?;

    let response = client.receive_response().await?;
    print_response(&response);

    // Disconnect
    client.disconnect().await?;
    println!("\nDisconnected.");

    Ok(())
}

fn print_response(messages: &[Message]) {
    for msg in messages {
        match msg {
            Message::Assistant(assistant) => {
                for block in &assistant.content {
                    if let ContentBlock::Text(text) = block {
                        println!("Claude: {}", text.text);
                    }
                }
            }
            Message::Result(result) => {
                if let Some(cost) = result.total_cost_usd {
                    println!("  (Cost: ${:.4})", cost);
                }
            }
            _ => {}
        }
    }
}
