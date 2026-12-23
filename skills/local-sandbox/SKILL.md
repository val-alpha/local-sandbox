---
name: local-sandbox
description: Use the local sandbox MCP server tools, agent workflow, and security rules.
---

# Local Sandbox

Use this guide after setting up the MCP server using the repository README.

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
