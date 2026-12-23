---
name: local-sandbox
description: Setup, initialize, and use the local sandbox MCP server and its AI agent tools.
---

# Local Sandbox

Use this guide from the repository root to set up and initialize the MCP server.

## Setup

1. Install Rust/Cargo with [rustup](https://rustup.rs/).
2. Copy `.env.example` to `.env`.
3. Set these values:
   - `SANDBOX_ROOT`: absolute path to an existing agent workspace directory, separate from the repository.
   - `MCP_TOKEN`: a long random token.
   - `MCP_HOST`: `127.0.0.1`.
   - `MCP_PORT`: `8787`.
4. Create the agent workspace directory if it does not exist. The server does not create `SANDBOX_ROOT`.
5. Build and start the server:

```sh
cargo build --release
./scripts/start.sh
```

On Windows PowerShell:

```powershell
Copy-Item .env.example .env
powershell -ExecutionPolicy Bypass -File scripts\start.ps1
```

## Initialize the MCP connection

The server exposes MCP Streamable HTTP at `/mcp` on loopback only.

Use the endpoint `http://127.0.0.1:8787/mcp` with this header:

```text
Authorization: Bearer YOUR_TOKEN
```

Prefer the header over a token in the URL because URLs can appear in logs. Initialize the MCP session, then call `tools/list` to retrieve the authoritative JSON schemas.

## Available tools

| Tool | Purpose | Inputs |
| --- | --- | --- |
| `ping` | Check connectivity. | None |
| `get_workspace_info` | Get the sandbox root, platform, and shell isolation status. | None |
| `list_files` | List files and directories. | Optional `path`, optional `recursive` |
| `search_files` | Literal search in names and/or text contents. | Required `query`; optional `path`, `searchIn` (`name`, `content`, `both`), `caseSensitive` |
| `read_file` | Read a UTF-8 text file up to 2 MB. | Required `path` |
| `write_file` | Create or overwrite a text file and create parent directories. | Required `path`, `content` |
| `edit_file` | Replace exactly one occurrence of text. | Required `path`, `oldString`, `newString` |
| `run_shell` | Execute a command with the sandbox root as `cwd`. | Required `command` |

## Recommended agent flow

1. Call `ping` to verify connectivity.
2. Call `get_workspace_info` to confirm the root.
3. Call `list_files` to inspect the workspace.
4. Use the file tools for workspace work.
5. Use `run_shell` only when command execution is necessary.

## Security notes

- File-tool paths must be relative to `SANDBOX_ROOT`. Absolute paths, `..` escapes, and symlinks outside the root are rejected.
- `run_shell` is not an OS security boundary. It only sets `cwd` and gives instructions.
- The server requires a token and binds to loopback only. Never expose it publicly.
- Never commit `.env` or real tokens.
