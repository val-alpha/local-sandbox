# Local Sandbox MCP (Rust)

Lightweight MCP server for Windows, Linux, and macOS. The release build produces a native binary and does not require Node.js, Docker, or another runtime.

## LLM entry point

AI agents can read [llm.txt](llm.txt) for copyable setup and MCP initialization instructions.

Copy this prompt into your AI agent:

```text
Clone https://github.com/val-alpha/local-sandbox.git, then read llm.txt in the repository root and follow all instructions to set up the MCP server and the local-sandbox agent skill.
```

## AI agent quick start

Copy and run these commands on Linux/macOS:

```sh
git clone https://github.com/val-alpha/local-sandbox.git
cd local-sandbox
cp .env.example .env
mkdir -p "$HOME/agent-work"
cargo build --release
```

Edit `.env` with a real token and the absolute path of the workspace you created. Start the server with `./scripts/start.sh`, configure your MCP client using [Agent configuration](#agent-configuration), and load [skills/local-sandbox/SKILL.md](skills/local-sandbox/SKILL.md) as the agent skill.

## Vibe CLI plugin

The repository follows the Agent Plugins 1.0 format. `plugin.json` declares the plugin and `mcp.json` starts the MCP server over stdio with `cargo run --release -- --stdio`, without storing credentials in the manifest.

Install as a user plugin:

```sh
git clone https://github.com/val-alpha/local-sandbox.git ~/.vibe/plugins/local-sandbox
cd ~/.vibe/plugins/local-sandbox
cp .env.example .env
mkdir -p "$HOME/agent-work"
```

For a project plugin, clone into `.vibe/plugins/local-sandbox` instead. Edit `.env` with a real token and the absolute workspace path. In Vibe CLI, run `/reload-plugins`, then `/plugins`. The skill is available as `/local-sandbox:local-sandbox`.

Plugin support is experimental and may change.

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

Initialize the MCP session using the endpoint and bearer header below, then call `tools/list` to retrieve the authoritative JSON schemas. Prefer the header over a token in the URL because URLs can appear in logs.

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

After connecting, request the available tools:

```json
{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}
```

## Verification

```sh
cargo test
cargo check
cargo build --release
```

The stdio transport supports end-to-end verification of `initialize`, `tools/list`, and all eight tools: `ping`, `get_workspace_info`, `list_files`, `search_files`, `read_file`, `write_file`, `edit_file`, and `run_shell`.

On Linux/macOS, run a quick stdio smoke test:

```sh
mkdir -p /tmp/local-sandbox-smoke
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}' | MCP_TOKEN=test-token SANDBOX_ROOT=/tmp/local-sandbox-smoke cargo run --release -- --stdio
```

For Vibe CLI 2.9.4, the stdio MCP client passed end-to-end calls for all eight tools, and the Vibe skill parser accepted `local-sandbox`. A live model test also confirmed that the model invoked `localsandbox_ping`, received `pong`, and loaded the `local-sandbox` skill, with a cost cap.

For Vibe CLI, run `/reload-plugins` and `/plugins` to validate the plugin. If the installed MCP dependency is incompatible, use a clean virtual environment with `mcp<2`. Live model testing requires credentials supplied through your environment; never commit or export credentials.
