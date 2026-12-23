use crate::{mcp::handle_payload, workspace::Workspace};
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};

pub fn run(workspace: &Workspace) -> Result<(), String> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    run_with_io(workspace, stdin.lock(), stdout.lock())
}

pub fn run_with_io<R: BufRead, W: Write>(
    workspace: &Workspace,
    reader: R,
    mut writer: W,
) -> Result<(), String> {
    for line in reader.lines() {
        let line = line.map_err(|error| error.to_string())?;
        if line.trim().is_empty() {
            continue;
        }

        let response = match serde_json::from_str::<Value>(&line) {
            Ok(payload) => handle_payload(workspace, &payload),
            Err(_) => Some(json!({
                "jsonrpc": "2.0",
                "error": {"code": -32700, "message": "Parse error"},
                "id": null
            })),
        };

        if let Some(response) = response {
            serde_json::to_writer(&mut writer, &response).map_err(|error| error.to_string())?;
            writer.write_all(b"\n").map_err(|error| error.to_string())?;
            writer.flush().map_err(|error| error.to_string())?;
        }
    }
    Ok(())
}
