//! claude-worker: Efficient worker agent for straightforward tasks
//!
//! Usage:
//!   claude-worker "your task here"
//!   claude-worker --files src/lib.rs,src/main.rs "summarize these files"
//!   claude-worker --model sonnet "complex task requiring more reasoning"

use claude_agent_sdk::{query, ClaudeAgentOptions, ContentBlock, Message};
use std::env;
use std::time::Instant;

// Single-line system prompt to avoid shell escaping issues with cmd.exe → WSL round-trip
const WORKER_SYSTEM_PROMPT: &str = "You are a focused worker agent. Execute tasks exactly. RULES: Execute task only, no explanations unless asked, prefer structured output (lists/tables/code), be concise. End with 'Done: [what]'.";

fn print_usage() {
    eprintln!("claude-worker - Efficient worker agent for straightforward tasks");
    eprintln!();
    eprintln!("Usage:");
    eprintln!("  claude-worker <task>");
    eprintln!("  claude-worker --files <paths> <task>");
    eprintln!("  claude-worker --model <haiku|sonnet> <task>");
    eprintln!();
    eprintln!("Examples:");
    eprintln!("  claude-worker \"List all functions in src/lib.rs\"");
    eprintln!("  claude-worker --files src/lib.rs,src/main.rs \"count lines of code\"");
    eprintln!("  claude-worker --model sonnet \"refactor this complex function\"");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_usage();
        std::process::exit(1);
    }

    let mut model = "claude-3-5-haiku-20241022".to_string();
    let mut files: Option<String> = None;
    let mut task: Option<String> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                print_usage();
                std::process::exit(0);
            }
            "--model" | "-m" => {
                i += 1;
                if i < args.len() {
                    model = match args[i].as_str() {
                        "haiku" => "claude-3-5-haiku-20241022".to_string(),
                        "sonnet" => "claude-sonnet-4-20250514".to_string(),
                        "opus" => "claude-opus-4-5-20251101".to_string(),
                        other => other.to_string(),
                    };
                }
            }
            "--files" | "-f" => {
                i += 1;
                if i < args.len() {
                    files = Some(args[i].clone());
                }
            }
            _ => {
                task = Some(args[i].clone());
            }
        }
        i += 1;
    }

    let task = match task {
        Some(t) => t,
        None => {
            eprintln!("Error: No task specified");
            print_usage();
            std::process::exit(1);
        }
    };

    // Build the prompt
    let mut prompt = task.clone();
    if let Some(ref file_list) = files {
        prompt = format!("{}\n\nFiles to operate on:\n{}", task, file_list.replace(",", "\n"));
    }

    eprintln!("[worker] Task: {}", task);
    eprintln!("[worker] Model: {}", model);
    if let Some(ref f) = files {
        eprintln!("[worker] Files: {}", f);
    }
    eprintln!();

    let start = Instant::now();

    let options = ClaudeAgentOptions::new()
        .with_model(&model)
        .with_max_turns(1)
        .with_system_prompt(WORKER_SYSTEM_PROMPT)
        .with_tools(vec![]); // Disable all tools for pure text responses

    match query(&prompt, options).await {
        Ok(messages) => {
            let mut response_text = String::new();
            let mut cost_usd = None;
            let mut duration_ms = 0i64;

            for msg in &messages {
                match msg {
                    Message::Assistant(assistant) => {
                        for block in &assistant.content {
                            if let ContentBlock::Text(text) = block {
                                response_text.push_str(&text.text);
                            }
                        }
                    }
                    Message::Result(result) => {
                        cost_usd = result.total_cost_usd;
                        duration_ms = result.duration_ms;
                    }
                    _ => {}
                }
            }

            // Print the response to stdout
            println!("{}", response_text);

            // Print stats to stderr
            let elapsed = start.elapsed();
            eprintln!();
            eprintln!("[worker] Done in {:.1}s | API: {}ms | Cost: ${:.4}",
                elapsed.as_secs_f64(),
                duration_ms,
                cost_usd.unwrap_or(0.0)
            );
        }
        Err(e) => {
            eprintln!("[worker] Error: {}", e);
            std::process::exit(1);
        }
    }

    Ok(())
}
