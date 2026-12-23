use crate::workspace::{SearchLocation, Workspace};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{env, path::Path, process::Command};

fn tool(name: &str, description: &str, properties: Value, required: &[&str]) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": {
            "type": "object",
            "properties": properties,
            "required": required,
            "additionalProperties": false
        }
    })
}

pub fn tool_definitions() -> Vec<Value> {
    vec![
        tool("ping", "Check whether the MCP server is reachable.", json!({}), &[]),
        tool(
            "get_workspace_info",
            "Get the sandbox root, platform, and shell isolation status.",
            json!({}),
            &[],
        ),
        tool(
            "list_files",
            "List files and directories inside the sandbox root.",
            json!({
                "path": {"type": "string", "description": "Relative directory path."},
                "recursive": {"type": "boolean", "description": "List recursively."}
            }),
            &[],
        ),
        tool(
            "search_files",
            "Search file names and/or text file contents inside the sandbox root. Literal, case-insensitive by default.",
            json!({
                "query": {"type": "string"},
                "path": {"type": "string"},
                "searchIn": {"type": "string", "enum": ["name", "content", "both"]},
                "caseSensitive": {"type": "boolean"}
            }),
            &["query"],
        ),
        tool(
            "read_file",
            "Read a UTF-8 text file inside the sandbox root.",
            json!({"path": {"type": "string"}}),
            &["path"],
        ),
        tool(
            "write_file",
            "Create or overwrite a UTF-8 text file inside the sandbox root. Parent directories are created.",
            json!({
                "path": {"type": "string"},
                "content": {"type": "string"}
            }),
            &["path", "content"],
        ),
        tool(
            "edit_file",
            "Replace one exact occurrence of oldString in a file inside the sandbox root.",
            json!({
                "path": {"type": "string"},
                "oldString": {"type": "string"},
                "newString": {"type": "string"}
            }),
            &["path", "oldString", "newString"],
        ),
        tool(
            "run_shell",
            "Run a command with cwd set to the sandbox root. Use cmd syntax on Windows and bash/sh syntax on Linux/macOS. Only run commands that read or modify files inside the sandbox root. WARNING: this tool does NOT enforce OS-level filesystem isolation; shell instructions are not a security boundary.",
            json!({"command": {"type": "string"}}),
            &["command"],
        ),
    ]
}

#[derive(Deserialize)]
struct ListArgs {
    path: Option<String>,
    recursive: Option<bool>,
}

#[derive(Deserialize)]
struct SearchArgs {
    query: String,
    path: Option<String>,
    #[serde(rename = "searchIn")]
    search_in: Option<SearchLocation>,
    #[serde(rename = "caseSensitive")]
    case_sensitive: Option<bool>,
}

#[derive(Deserialize)]
struct PathArgs {
    path: String,
}

#[derive(Deserialize)]
struct WriteArgs {
    path: String,
    content: String,
}

#[derive(Deserialize)]
struct EditArgs {
    path: String,
    #[serde(rename = "oldString")]
    old_string: String,
    #[serde(rename = "newString")]
    new_string: String,
}

#[derive(Deserialize)]
struct ShellArgs {
    command: String,
}

fn shell_command(command_line: &str) -> Command {
    #[cfg(windows)]
    {
        let mut command =
            Command::new(env::var("ComSpec").unwrap_or_else(|_| "cmd.exe".to_string()));
        command.arg("/C").arg(command_line);
        command
    }
    #[cfg(not(windows))]
    {
        let shell = if Path::new("/bin/bash").exists() {
            "/bin/bash"
        } else {
            "/bin/sh"
        };
        let mut command = Command::new(shell);
        command.arg("-c").arg(command_line);
        command
    }
}

pub fn call_tool(workspace: &Workspace, name: &str, args: &Value) -> Result<String, String> {
    match name {
        "ping" => Ok("pong".to_string()),
        "get_workspace_info" => Ok(json!({
            "root": workspace.root().to_string_lossy(),
            "platform": env::consts::OS,
            "shellIsolation": "none; instructions only"
        })
        .to_string()),
        "list_files" => {
            let args: ListArgs =
                serde_json::from_value(args.clone()).map_err(|error| error.to_string())?;
            let entries = workspace.list(
                args.path.as_deref().unwrap_or("."),
                args.recursive.unwrap_or(false),
            )?;
            serde_json::to_string_pretty(&entries).map_err(|error| error.to_string())
        }
        "search_files" => {
            let args: SearchArgs =
                serde_json::from_value(args.clone()).map_err(|error| error.to_string())?;
            let result = workspace.search(
                &args.query,
                args.path.as_deref().unwrap_or("."),
                args.search_in.unwrap_or(SearchLocation::Both),
                args.case_sensitive.unwrap_or(false),
            )?;
            serde_json::to_string_pretty(&result).map_err(|error| error.to_string())
        }
        "read_file" => {
            let args: PathArgs =
                serde_json::from_value(args.clone()).map_err(|error| error.to_string())?;
            workspace.read_file(&args.path)
        }
        "write_file" => {
            let args: WriteArgs =
                serde_json::from_value(args.clone()).map_err(|error| error.to_string())?;
            let written = workspace.write_file(&args.path, &args.content)?;
            Ok(format!("Wrote {written}"))
        }
        "edit_file" => {
            let args: EditArgs =
                serde_json::from_value(args.clone()).map_err(|error| error.to_string())?;
            let edited = workspace.edit_file(&args.path, &args.old_string, &args.new_string)?;
            Ok(format!("Updated {edited}"))
        }
        "run_shell" => {
            let args: ShellArgs =
                serde_json::from_value(args.clone()).map_err(|error| error.to_string())?;
            let output = shell_command(&args.command)
                .current_dir(workspace.root())
                .env("SANDBOX_ROOT", workspace.root())
                .output()
                .map_err(|error| error.to_string())?;
            Ok(json!({
                "exitCode": output.status.code().unwrap_or(1),
                "stdout": String::from_utf8_lossy(&output.stdout).into_owned(),
                "stderr": String::from_utf8_lossy(&output.stderr).into_owned()
            })
            .to_string())
        }
        _ => Err(format!("Unknown tool: {name}")),
    }
}

pub fn handle_rpc(workspace: &Workspace, message: &Value) -> Option<Value> {
    let id = message.get("id").cloned();
    let Some(method) = message.get("method").and_then(Value::as_str) else {
        return Some(json!({
            "jsonrpc": "2.0",
            "id": id.unwrap_or(Value::Null),
            "error": {"code": -32600, "message": "Invalid Request"}
        }));
    };
    let params = message.get("params").cloned().unwrap_or(Value::Null);

    let result = match method {
        "initialize" => {
            let protocol_version = params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or("2025-03-26");
            json!({
                "protocolVersion": protocol_version,
                "capabilities": {"tools": {"listChanged": false}},
                "serverInfo": {"name": "local-sandbox", "version": "0.1.0"}
            })
        }
        "notifications/initialized" | "notifications/cancelled" => return None,
        "ping" => json!({}),
        "tools/list" => json!({"tools": tool_definitions()}),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            match call_tool(workspace, name, &args) {
                Ok(text) => json!({"content": [{"type": "text", "text": text}]}),
                Err(error) => json!({
                    "content": [{"type": "text", "text": error}],
                    "isError": true
                }),
            }
        }
        _ => {
            if id.is_none() {
                return None;
            }
            return Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": {"code": -32601, "message": "Method not found"}
            }));
        }
    };

    id.map(|id| json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

pub fn handle_payload(workspace: &Workspace, payload: &Value) -> Option<Value> {
    if let Some(messages) = payload.as_array() {
        let responses: Vec<Value> = messages
            .iter()
            .filter_map(|message| handle_rpc(workspace, message))
            .collect();
        if responses.is_empty() {
            None
        } else {
            Some(Value::Array(responses))
        }
    } else {
        handle_rpc(workspace, payload)
    }
}
