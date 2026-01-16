# claude-agent-sdk-rs

Rust bindings for the Claude Code CLI.

## What it does

Spawns the Claude CLI as a subprocess, sends prompts via stdin, reads responses via stdout. Supports one-shot queries, multi-turn conversations, and streaming.

## Requirements

- Rust 1.75+
- Claude Code CLI installed (`npm install -g @anthropic-ai/claude-code`)
- `ANTHROPIC_API_KEY` set

## Usage

```rust
use claude_agent_sdk::{query, ClaudeAgentOptions};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = ClaudeAgentOptions::new()
        .with_model("claude-sonnet-4-20250514")
        .bypass_permissions();

    let messages = query("What is 2 + 2?", options).await?;
    // messages contains the response
    Ok(())
}
```

### Streaming

```rust
use claude_agent_sdk::{query_stream_deltas, ClaudeAgentOptions, StreamingEvent};

let options = ClaudeAgentOptions::new().bypass_permissions();
let mut rx = query_stream_deltas("Count to 10", options)?;

while let Some(event) = rx.recv().await {
    if let StreamingEvent::ContentBlockDelta { delta, .. } = event {
        if let Some(text) = delta.as_text() {
            print!("{}", text);
        }
    }
}
```

### Multi-turn

```rust
use claude_agent_sdk::{conversation, ClaudeAgentOptions};

let options = ClaudeAgentOptions::new().bypass_permissions();
let result = conversation(vec![
    "Remember the number 42",
    "What number did I tell you?",
], options).await?;
```

## API

- `query(prompt, options)` - One-shot, returns complete response
- `query_stream(prompt, options)` - Stream complete messages as they arrive
- `query_stream_deltas(prompt, options)` - SSE-style streaming, text arrives in chunks
- `conversation(prompts, options)` - Multi-turn conversation

## Options

```rust
ClaudeAgentOptions::new()
    .with_model("claude-opus-4")
    .with_system_prompt("...")
    .with_max_turns(10)
    .with_cwd("/path")
    .bypass_permissions()
```

## Building

```
cargo build --release
```

## Examples

```
cargo run --example simple_query
cargo run --example delta_test
```

## License

MIT
