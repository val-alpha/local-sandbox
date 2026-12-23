use local_sandbox_mcp::{stdio::run_with_io, workspace::Workspace};
use serde_json::Value;
use std::io::Cursor;
use tempfile::tempdir;

#[test]
fn stdio_handles_requests_notifications_and_parse_errors() {
    let root = tempdir().unwrap();
    let workspace = Workspace::new(root.path()).unwrap();
    let input = concat!(
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\",\"params\":{}}\n",
        "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
        "not-json\n"
    );
    let mut output = Vec::new();

    run_with_io(&workspace, Cursor::new(input.as_bytes()), &mut output).unwrap();

    let text = String::from_utf8(output).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2);

    let response: Value = serde_json::from_str(lines[0]).unwrap();
    assert_eq!(response["id"], 1);
    assert!(response["result"]["tools"].is_array());

    let error: Value = serde_json::from_str(lines[1]).unwrap();
    assert_eq!(error["error"]["code"], -32700);
}
