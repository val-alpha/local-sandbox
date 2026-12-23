# Local Sandbox MCP (Rust)

Lightweight MCP server for Windows, Linux, and macOS. The release build produces a native binary and does not require Node.js, Docker, or another runtime.

## Agent skill

See [skills/local-sandbox/SKILL.md](skills/local-sandbox/SKILL.md) for setup, MCP initialization, available agent tools, and security guidance.

## Tools

- `ping`
- `get_workspace_info`
- `list_files`
- `search_files`: literal search in file names and/or text contents
- `read_file`
- `write_file`
- `edit_file`: exact single-occurrence replacement
- `run_shell`: shell command with the sandbox root as `cwd`

`write_file` creates parent directories.

## Security model

File tools reject absolute paths, `..` escapes, and symlinks that resolve outside `SANDBOX_ROOT`.

**`run_shell` is not an OS security boundary.** It only sets `cwd` and provides strong instructions. A shell command can still read or write outside the sandbox. Do not use it with untrusted agents if host files must be protected. Hard confinement requires OS-level isolation such as a sandbox, VM, or container, which is not included here.

The HTTP server only allows loopback hosts and requires a bearer token. Never commit `.env` or real tokens.

## Requirements

- Rust/Cargo, installed with [rustup](https://rustup.rs/)

## Setup

```sh
cargo build --release
cp .env.example .env
```

On Windows PowerShell:

```powershell
Copy-Item .env.example .env
```

Edit `.env`:

```dotenv
MCP_TOKEN=replace-with-a-long-random-token
SANDBOX_ROOT=/absolute/path/to/agent-work
MCP_HOST=127.0.0.1
MCP_PORT=8787
```

On Windows, use a path such as `C:/Users/<User>/agent-work`.

`SANDBOX_ROOT` must be an existing directory for agent files, separate from the repository containing the server code. The server does not create this directory, so create it before starting the server.

Generate a token with `openssl rand -hex 32` on Linux/macOS, or use any local password generator on Windows.

## Start

Windows PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\start.ps1
```

Linux/macOS:

```sh
./scripts/start.sh
```

Or run the binary directly:

```sh
./target/release/local-sandbox-mcp
```

On Windows:

```powershell
.\target\release\local-sandbox-mcp.exe
```

## Agent configuration

Example MCP client configuration; exact field names depend on the client:

```json
{
  "mcpServers": {
    "local-sandbox": {
      "url": "http://127.0.0.1:8787/mcp",
      "headers": {
        "Authorization": "Bearer PASTE_YOUR_TOKEN_HERE"
      }
    }
  }
}
```

## Verification

```sh
cargo test
cargo check
cargo build --release
```
