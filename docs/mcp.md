# Read-only MCP server

Run `rattle-check mcp` in the trusted project directory. Use a client that supports the [2025-06-18 protocol](https://modelcontextprotocol.io/specification/2025-06-18/basic/lifecycle) over standard input and output. The server is optional. Installing skills does not start it or change your client configuration.

For clients using an mcpServers object, this is the launch command.

```json
{
  "mcpServers": {
    "rattle-check": {
      "command": "rattle-check",
      "args": ["mcp"]
    }
  }
}
```

Confirm the working directory in your client. All three tools accept an optional relative path within that directory. They return a JSON report in text content.

| Tool | Result |
| --- | --- |
| scan | Declared bounded checks and witnesses |
| scout | Inventory of named functions |
| map | File-level counts of evidence |

The server exposes no command execution, installation or writes. It rejects parent traversal and paths resolving outside the workspace. Client settings control when the model can request these tools. Leave the server disconnected if you only want explicit skill invocations.

Run `cargo test --locked --test cli mcp_stdio` to replay initialization, tool discovery, a scan and rejected requests.
