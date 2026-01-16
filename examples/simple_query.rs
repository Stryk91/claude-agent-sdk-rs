//! Simple one-shot query example.
//!
//! Run with: cargo run --example simple_query

use claude_agent_sdk::{query, ClaudeAgentOptions, ContentBlock, Message};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Configure the agent options
    // Note: bypass_permissions() doesn't work when running as root
    let options = ClaudeAgentOptions::new()
        .with_model("claude-sonnet-4-5")
        .with_max_turns(5);

    println!("Querying Claude...\n");

    // Send a simple query
    let messages = query("What is the capital of France? Be brief.", options).await?;

    // Process the response
    for msg in messages {
        match msg {
            Message::Assistant(assistant) => {
                for block in assistant.content {
                    if let ContentBlock::Text(text) = block {
                        println!("Claude: {}", text.text);
                    }
                }
            }
            Message::Result(result) => {
                println!("\n---");
                println!("Turns: {}", result.num_turns);
                println!("Duration: {}ms", result.duration_ms);
                if let Some(cost) = result.total_cost_usd {
                    println!("Cost: ${:.4}", cost);
                }
            }
            _ => {}
        }
    }

    Ok(())
}
