use local_sandbox_mcp::{mcp::handle_payload, workspace::Workspace};
use serde_json::{json, Value};
use tempfile::tempdir;

fn request(id: i32, method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
}

#[test]
fn lists_common_agent_tools() {
    let root = tempdir().unwrap();
    let workspace = Workspace::new(root.path()).unwrap();
    let response = handle_payload(&workspace, &request(1, "tools/list", json!({}))).unwrap();
    let tools = response["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = tools
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    for expected in [
        "ping",
        "get_workspace_info",
        "list_files",
        "search_files",
        "read_file",
        "write_file",
        "edit_file",
        "run_shell",
    ] {
        assert!(names.contains(&expected), "missing tool {expected}");
    }
}

#[test]
fn file_tools_work_through_mcp() {
    let root = tempdir().unwrap();
    let workspace = Workspace::new(root.path()).unwrap();

    let write = handle_payload(
        &workspace,
        &request(
            2,
            "tools/call",
            json!({"name": "write_file", "arguments": {"path": "note.txt", "content": "hello agent"}}),
        ),
    )
    .unwrap();
    assert!(write["result"]["isError"].is_null());

    let read = handle_payload(
        &workspace,
        &request(
            3,
            "tools/call",
            json!({"name": "read_file", "arguments": {"path": "note.txt"}}),
        ),
    )
    .unwrap();
    assert_eq!(read["result"]["content"][0]["text"], "hello agent");

    let denied = handle_payload(
        &workspace,
        &request(
            4,
            "tools/call",
            json!({"name": "write_file", "arguments": {"path": "../escape.txt", "content": "no"}}),
        ),
    )
    .unwrap();
    assert_eq!(denied["result"]["isError"], true);
}

#[test]
fn shell_runs_with_workspace_cwd() {
    let root = tempdir().unwrap();
    let workspace = Workspace::new(root.path()).unwrap();
    let command = if cfg!(windows) { "cd" } else { "pwd" };
    let response = handle_payload(
        &workspace,
        &request(
            5,
            "tools/call",
            json!({"name": "run_shell", "arguments": {"command": command}}),
        ),
    )
    .unwrap();
    let text = response["result"]["content"][0]["text"].as_str().unwrap();
    let shell: Value = serde_json::from_str(text).unwrap();
    assert_eq!(shell["exitCode"], 0);
    assert!(!shell["stdout"].as_str().unwrap().is_empty());
}
