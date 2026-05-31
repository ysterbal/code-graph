# Code Graph Tool

Build knowledge graphs from source code for Retrieval-Augmented Generation (GraphRAG). Parse codebases to track dependencies, store the graph locally in SQLite, and inject structured context into LLM prompts.

## Features

- **Multi-language support**: Parse Python, Rust, JavaScript/TypeScript, Go, Java, and C/C++
- **Dependency tracking**: Resolve imports, function calls, and class inheritance
- **Local storage**: SQLite database with checksum-based incremental updates
- **LLM integration**: Inject relevant structured context into prompts
- **Dual API**: MCP Server for Claude/Cursor or REST API for custom integrations
- **Privacy-focused**: All parsing and graph storage stays on your machine

## Prerequisites

Before you begin, ensure you have:

- Rust 1.70 or later installed
- An OpenAI API key (or compatible LLM provider)

## Quick Start

### Installation

Clone the repository and build the project:

```bash
git clone https://github.com/your-org/code-graph.git
cd code-graph
cargo build --release
```

### Basic Usage

Parse a codebase and query a specific function:

```bash
cargo run --release -- \
  --path ./src \
  --target "main.rs:main" \
  --prompt "Explain what this function does"
```

### Discovery Mode

Search for functions by name pattern:

```bash
# Search only mode
cargo run --release -- \
  --discover-name "calculate_sum" \
  --search-only

# Discovery with LLM analysis
cargo run --release -- \
  --discover-name "process_data" \
  --prompt "Analyze this function's error handling"
```

### Customize Context Retrieval

Adjust dependency depth and token limits:

```bash
cargo run --release -- \
  --path ./src \
  --target "parser.rs:parse_file" \
  --depth 3 \
  --max-tokens 5000 \
  --prompt "What are the dependencies of this function?"
```

## Configuration

### Environment Variables

Set these environment variables to configure LLM integration:

| Variable | Default | Description |
| ---------- | --------- | ------------- |
| `OPENAI_BASE_URL` | `https://api.openai.com/v1` | LLM API endpoint |
| `OPENAI_API_KEY` | (required) | API authentication key |
| `OPENAI_MODEL` | `gpt-4o-mini` | Model to use for analysis |

Example setup:

```bash
export OPENAI_BASE_URL="https://api.openai.com/v1"
export OPENAI_API_KEY="your-api-key-here"
export OPENAI_MODEL="gpt-4o-mini"
```

### TOML Configuration

Use a config file for persistent settings. Create `.graphrag.toml`:

```toml
[database]
path = "graphrag.db"
max_connections = 5

[llm]
base_url = "https://api.openai.com/v1"
model = "gpt-4o-mini"

[parser]
max_depth = 2
max_tokens = 2000
```

Load with `--config .graphrag.toml`.

## Server Modes

### MCP Server (Claude/Cursor)

Expose the tool as an MCP server for AI client integration:

```bash
cargo run --release --bin mcp-server
```

**Supported clients:** Claude Desktop, Cursor IDE, Continue.dev, and any MCP-compatible client.

#### Configure for Claude Desktop

Create `~/.config/claude/mcp.json`:

```json
{
  "mcpServers": {
    "code-graph": {
      "command": "cargo",
      "args": ["run", "--release", "--bin", "mcp-server"],
      "env": {}
    }
  }
}
```

### REST API Server

Start a RESTful API server for custom integrations:

```bash
cargo run --release --bin api-server
```

**Available endpoints:**

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/search` | POST | Search for nodes by name pattern |
| `/context` | POST | Get detailed context for a node |
| `/dependencies` | POST | Get full dependency graph |
| `/files` | POST | List all parsed files |

#### API Example (cURL)

```bash
# Search for functions
curl -X POST http://localhost:3000/search \
  -H "Content-Type: application/json" \
  -d '{"pattern": "main", "node_type": "Function"}'

# Get node context
curl -X POST http://localhost:3000/context \
  -H "Content-Type: application/json" \
  -d '{"node_id": "src/main.rs:main", "max_depth": 2}'
```

## CLI Reference

```
Usage: code-graph [OPTIONS] --path <PATH> [--target <TARGET>]

Options:
  -p, --path <PATH>
          The path to a file or directory to parse [default: src]

  -t, --target <TARGET>
          The target node to fetch context for (e.g., "src/sample.py:main")

      --discover-name <NAME>
          Function or class name to discover

      --prompt <PROMPT>
          The prompt to send to the LLM [default: ""]

      --search-only
          Only search for nodes, don't call LLM

  -d, --depth <DEPTH>
          Maximum depth for dependency context retrieval [default: 2]

  -m, --max-tokens <TOKENS>
          Maximum token limit for context generation [default: 2000]

      --config <CONFIG_FILE>
          Path to configuration file

  -h, --help
          Print help

  -V, --version
          Print version
```

## Architecture

### Data Model

**Nodes:**

- `File` - Source code files with metadata (path, language, size, checksum)
- `Function` - Functions/methods with signatures and line numbers
- `Class` - Class definitions with inheritance information
- `Stub` - Forward references for unresolved dependencies

**Edges:**

- `Contains` - File contains function/class
- `Calls` - Function calls another function
- `Imports` - File imports a module
- `InheritsFrom` - Class inherits from parent class

**Node ID format:**

- Files: `file_path` (e.g., `src/main.rs`)
- Functions: `file_path:function_name` (e.g., `src/main.rs:main`)
- Classes: `file_path:class_name` (e.g., `src/models.py:User`)

### Tech Stack

| Category | Technology | Purpose |
|----------|------------|---------|
| Language | Rust 2021 Edition | Performance, memory safety |
| Async Runtime | Tokio | Async/await concurrency |
| CLI Framework | Clap v4 | Command-line parsing |
| Code Parsing | Tree-sitter | Multi-language AST extraction |
| Graph Library | Petgraph v0.6 | Graph data structures |
| Database | SQLx + SQLite | Local persistence |
| HTTP Client | Reqwest | LLM API calls |
| API Server | Axum v0.7 | REST endpoints |

## Supported Languages

| Language | Extensions | Status |
|----------|------------|--------|
| Python | `.py` | ✅ Full |
| Rust | `.rs` | ✅ Full |
| JavaScript | `.js` | ✅ Full |
| TypeScript | `.ts`, `.tsx` | ✅ Full |
| Go | `.go` | ✅ Full |
| Java | `.java` | ✅ Full |
| C++ | `.cpp`, `.cc`, `.cxx` | ✅ Full |
| C | `.c`, `.h` | ✅ Full |

## Testing

Run the test suite:

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_full_parsing_and_querying
```

## Security

This tool includes several security features:

- **Local-first**: All data stays on your machine
- **No hardcoded secrets**: API keys come from environment variables only
- **Parameterized queries**: SQL injection prevention
- **Input validation**: Whitelist-based file extension filtering
- **Safe file access**: Paths controlled by internal graph, not direct user input

## Development

### Build from Source

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Run all targets
cargo build --all-targets
```

### Code Quality

```bash
# Format code
cargo fmt

# Lint with clippy
cargo clippy -- -D warnings

# Check formatting
cargo fmt --check
```

### Maintenance

```bash
# Clean build artifacts
cargo clean

# Remove database (when schema changes)
rm graphrag.db
```

## Common Issues

**Database schema changed:** Reset the database and reparse:
```bash
rm graphrag.db && cargo run -- --path ./src
```

**No nodes found:** Parse the codebase first before querying:
```bash
cargo run -- --path ./src
```

**API key required:** Set the `OPENAI_API_KEY` environment variable.

**Parse error for file:** Check file syntax or verify language support in the table above.

## Contributing

1. Fork the repository
2. Create your feature branch: `git checkout -b feature/amazing-feature`
3. Commit your changes: `git commit -m 'Add amazing feature'`
4. Push to the branch: `git push origin feature/amazing-feature`
5. Open a Pull Request

## License

This project is licensed under the MIT License — see the LICENSE file for details.

## Support

For issues, questions, or feature requests, open an issue on GitHub.
