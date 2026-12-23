use local_sandbox_mcp::workspace::{SearchLocation, Workspace};
use tempfile::tempdir;

#[test]
fn writes_reads_edits_lists_and_searches_inside_root() {
    let root = tempdir().unwrap();
    let workspace = Workspace::new(root.path()).unwrap();

    workspace
        .write_file("docs/a.txt", "hello world\nsecond line")
        .unwrap();
    assert_eq!(
        workspace.read_file("docs/a.txt").unwrap(),
        "hello world\nsecond line"
    );

    workspace.edit_file("docs/a.txt", "world", "there").unwrap();
    assert_eq!(
        workspace.read_file("docs/a.txt").unwrap(),
        "hello there\nsecond line"
    );

    let entries = workspace.list(".", true).unwrap();
    let paths: Vec<String> = entries.into_iter().map(|entry| entry.path).collect();
    assert!(paths.contains(&"docs".to_string()));
    assert!(paths.contains(&"docs/a.txt".to_string()));

    let name_matches = workspace
        .search("a.txt", ".", SearchLocation::Name, false)
        .unwrap();
    assert!(name_matches
        .matches
        .iter()
        .any(|item| item.path == "docs/a.txt"));

    let content_matches = workspace
        .search("second", "docs", SearchLocation::Content, false)
        .unwrap();
    assert!(content_matches
        .matches
        .iter()
        .any(|item| item.line == Some(2)));
}

#[test]
fn rejects_traversal_and_absolute_paths() {
    let root = tempdir().unwrap();
    let outside = tempdir().unwrap();
    let workspace = Workspace::new(root.path()).unwrap();

    assert!(workspace.write_file("../escape.txt", "no").is_err());
    assert!(workspace
        .read_file(outside.path().to_str().unwrap())
        .is_err());
}

#[test]
fn edit_requires_one_occurrence() {
    let root = tempdir().unwrap();
    let workspace = Workspace::new(root.path()).unwrap();
    workspace.write_file("a.txt", "foo foo").unwrap();
    assert!(workspace.edit_file("a.txt", "foo", "bar").is_err());
}

#[cfg(unix)]
#[test]
fn rejects_symlink_escape() {
    let root = tempdir().unwrap();
    let outside = tempdir().unwrap();
    let workspace = Workspace::new(root.path()).unwrap();
    std::os::unix::fs::symlink(outside.path(), root.path().join("link")).unwrap();
    assert!(workspace.write_file("link/escape.txt", "no").is_err());
}
