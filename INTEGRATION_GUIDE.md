# Integration Guide

Integrate Code Graph Tool into your workflow using the REST API or MCP Server. This guide covers common integration patterns, authentication, and examples.

## Prerequisites

Before you begin, ensure you have:

- Code Graph Tool installed and running
- An OpenAI API key configured
- The server mode you want to use (REST API or MCP Server)

## REST API Integration

### Starting the Server

Start the REST API server on port 3000:

```bash
cargo run --release --bin api-server
```

The server listens on `http://localhost:3000` by default.

### Authentication

The REST API uses OpenAI API keys for LLM integration. Configure via environment variables:

```bash
export OPENAI_API_KEY="your-api-key-here"
export OPENAI_BASE_URL="https://api.openai.com/v1"
export OPENAI_MODEL="gpt-4o-mini"
```

### API Endpoints

#### Search Nodes

Search for nodes by name pattern:

**Endpoint:** `POST /search`

**Request:**
```json
{
  "pattern": "main",
  "node_type": "Function"
}
```

**Response:**
```json
{
  "matches": [
    {
      "id": "src/main.rs:main",
      "name": "main",
      "type": "Function",
      "file_path": "src/main.rs"
    }
  ]
}
```

**cURL Example:**
```bash
curl -X POST http://localhost:3000/search \
  -H "Content-Type: application/json" \
  -d '{"pattern": "main", "node_type": "Function"}'
```

#### Get Node Context

Retrieve dependency context for a specific node:

**Endpoint:** `POST /context`

**Request:**
```json
{
  "node_id": "src/main.rs:main",
  "max_depth": 2,
  "max_tokens": 2000
}
```

**Response:**
```json
{
  "context": [
    "File: src/main.rs\nLanguage: Rust\n\nfn main() {\n    println!(\"Hello\");\n}",
    "Function: src/utils.rs:helper\nCalls: main"
  ]
}
```

**cURL Example:**
```bash
curl -X POST http://localhost:3000/context \
  -H "Content-Type: application/json" \
  -d '{"node_id": "src/main.rs:main", "max_depth": 2}'
```

#### Get Dependencies

Retrieve the full dependency graph for a node:

**Endpoint:** `POST /dependencies`

**Request:**
```json
{
  "node_id": "src/main.rs:main",
  "include_imports": true,
  "include_calls": true
}
```

**Response:**
```json
{
  "dependencies": {
    "nodes": [
      {"id": "src/main.rs:main", "type": "Function"},
      {"id": "src/utils.rs:helper", "type": "Function"}
    ],
    "edges": [
      {"source": "src/main.rs:main", "target": "src/utils.rs:helper", "relation": "Calls"}
    ]
  }
}
```

#### List Files

List all parsed files in the database:

**Endpoint:** `POST /files`

**Request:**
```json
{
  "language": null,
  "path_prefix": "src/"
}
```

**Response:**
```json
{
  "files": [
    {"path": "src/main.rs", "language": "rust", "size": 1024},
    {"path": "src/utils.rs", "language": "rust", "size": 2048}
  ]
}
```

### Error Handling

The API returns standard HTTP status codes:

| Status | Description |
|--------|-------------|
| 200 | Success |
| 400 | Bad request (invalid parameters) |
| 404 | Node not found |
| 500 | Server error |

**Error Response:**
```json
{
  "error": "Node not found: src/main.rs:nonexistent"
}
```

## MCP Server Integration

### Starting the MCP Server

Start the MCP server for integration with AI clients:

```bash
cargo run --release --bin mcp-server
```

### Supported Clients

- **Claude Desktop**: Native MCP support
- **Cursor IDE**: Built-in MCP compatibility
- **Continue.dev**: Open-source VS Code extension
- **Any MCP-compatible client**

### Configure for Claude Desktop

1. Create the MCP configuration directory:
```bash
mkdir -p ~/.config/claude
```

2. Create `mcp.json`:
```json
{
  "mcpServers": {
    "code-graph": {
      "command": "cargo",
      "args": ["run", "--release", "--bin", "mcp-server"],
      "env": {
        "OPENAI_API_KEY": "your-api-key-here",
        "OPENAI_BASE_URL": "https://api.openai.com/v1"
      }
    }
  }
}
```

3. Restart Claude Desktop to load the new configuration.

### Configure for Cursor IDE

1. Open Cursor Settings
2. Navigate to Features > MCP Servers
3. Click "Add New MCP Server"
4. Enter the following:
   - **Name**: code-graph
   - **Type**: Command
   - **Command**: `cargo run --release --bin mcp-server`
   - **Environment Variables**:
     - `OPENAI_API_KEY`: your-api-key-here
     - `OPENAI_BASE_URL`: https://api.openai.com/v1

### Available MCP Tools

The MCP server exposes the following tools:

#### `code_graph_search`

Search for nodes by pattern:

**Parameters:**
- `pattern` (string, required): Search pattern
- `node_type` (string, optional): Filter by node type (File, Function, Class)

#### `code_graph_context`

Get dependency context for a node:

**Parameters:**
- `node_id` (string, required): Node identifier (e.g., "src/main.rs:main")
- `max_depth` (integer, optional): Dependency depth [default: 2]
- `max_tokens` (integer, optional): Token limit [default: 2000]

#### `code_graph_dependencies`

Get full dependency graph:

**Parameters:**
- `node_id` (string, required): Node identifier
- `include_imports` (boolean, optional): Include import edges
- `include_calls` (boolean, optional): Include call edges

#### `code_graph_files`

List all parsed files:

**Parameters:**
- `language` (string, optional): Filter by language
- `path_prefix` (string, optional): Filter by path prefix

## Python Integration Example

Here's a complete Python client for the REST API:

```python
import requests
from typing import Optional, List, Dict, Any

class CodeGraphClient:
    def __init__(self, base_url: str = "http://localhost:3000"):
        self.base_url = base_url
    
    def search(
        self,
        pattern: str,
        node_type: Optional[str] = None
    ) -> List[Dict[str, Any]]:
        """Search for nodes by pattern."""
        response = requests.post(
            f"{self.base_url}/search",
            json={"pattern": pattern, "node_type": node_type}
        )
        response.raise_for_status()
        return response.json()["matches"]
    
    def get_context(
        self,
        node_id: str,
        max_depth: int = 2,
        max_tokens: int = 2000
    ) -> List[str]:
        """Get dependency context for a node."""
        response = requests.post(
            f"{self.base_url}/context",
            json={
                "node_id": node_id,
                "max_depth": max_depth,
                "max_tokens": max_tokens
            }
        )
        response.raise_for_status()
        return response.json()["context"]
    
    def get_dependencies(
        self,
        node_id: str,
        include_imports: bool = True,
        include_calls: bool = True
    ) -> Dict[str, Any]:
        """Get full dependency graph."""
        response = requests.post(
            f"{self.base_url}/dependencies",
            json={
                "node_id": node_id,
                "include_imports": include_imports,
                "include_calls": include_calls
            }
        )
        response.raise_for_status()
        return response.json()["dependencies"]
    
    def list_files(
        self,
        language: Optional[str] = None,
        path_prefix: Optional[str] = None
    ) -> List[Dict[str, Any]]:
        """List all parsed files."""
        response = requests.post(
            f"{self.base_url}/files",
            json={"language": language, "path_prefix": path_prefix}
        )
        response.raise_for_status()
        return response.json()["files"]


# Usage example
if __name__ == "__main__":
    client = CodeGraphClient()
    
    # Search for main function
    results = client.search(pattern="main", node_type="Function")
    print(f"Found {len(results)} matches")
    
    # Get context for first result
    if results:
        context = client.get_context(results[0]["id"])
        print("Context:")
        for item in context:
            print(f"  - {item[:100]}...")
```

## Node.js Integration Example

```javascript
const axios = require('axios');

class CodeGraphClient {
  constructor(baseUrl = 'http://localhost:3000') {
    this.baseURL = baseUrl;
  }

  async search(pattern, nodeType = null) {
    const response = await axios.post(`${this.baseURL}/search`, {
      pattern,
      node_type: nodeType
    });
    return response.data.matches;
  }

  async getContext(nodeId, maxDepth = 2, maxTokens = 2000) {
    const response = await axios.post(`${this.baseURL}/context`, {
      node_id: nodeId,
      max_depth: maxDepth,
      max_tokens: maxTokens
    });
    return response.data.context;
  }

  async getDependencies(nodeId, includeImports = true, includeCalls = true) {
    const response = await axios.post(`${this.baseURL}/dependencies`, {
      node_id: nodeId,
      include_imports: includeImports,
      include_calls: includeCalls
    });
    return response.data.dependencies;
  }

  async listFiles(language = null, pathPrefix = null) {
    const response = await axios.post(`${this.baseURL}/files`, {
      language,
      path_prefix: pathPrefix
    });
    return response.data.files;
  }
}

// Usage example
(async () => {
  const client = new CodeGraphClient();
  
  // Search for main function
  const results = await client.search('main', 'Function');
  console.log(`Found ${results.length} matches`);
  
  // Get context
  if (results.length > 0) {
    const context = await client.getContext(results[0].id);
    console.log('Context:', context);
  }
})();
```

## Best Practices

### Performance Optimization

- **Batch requests**: Combine multiple queries when possible
- **Cache results**: Store frequently accessed context locally
- **Limit depth**: Use appropriate `max_depth` values (1-3 recommended)
- **Token limits**: Set `max_tokens` based on your needs (2000-5000 typical)

### Error Handling

Always handle API errors gracefully:

```python
try:
    context = client.get_context("src/main.rs:main")
except requests.exceptions.HTTPError as e:
    if e.response.status_code == 404:
        print("Node not found")
    else:
        print(f"API error: {e}")
```

### Security Considerations

- **Never commit API keys**: Use environment variables
- **Validate inputs**: Sanitize all user-provided patterns
- **Rate limiting**: Implement request throttling for public APIs
- **HTTPS**: Use HTTPS in production deployments

## Troubleshooting

### Server won't start

Check that:
1. Rust is installed and `cargo` is in your PATH
2. No other process is using port 3000
3. OpenAI API key is set

### No nodes found

Ensure you've parsed the codebase first:
```bash
cargo run --release -- --path ./src
```

### Context is empty

Verify the node ID format:
- Files: `file_path` (e.g., `src/main.rs`)
- Functions: `file_path:function_name` (e.g., `src/main.rs:main`)

### Slow responses

Reduce `max_depth` and `max_tokens`:
```json
{
  "node_id": "src/main.rs:main",
  "max_depth": 1,
  "max_tokens": 1000
}
```

## Next Steps

- Review the [README.md](README.md) for CLI usage
- Check the [AGENTS.md](AGENTS.md) for development guidelines
- Explore the source code in `src/tools/api-server.rs` for API implementation details
