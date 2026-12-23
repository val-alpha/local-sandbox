use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Component, Path, PathBuf},
};

const MAX_READ_BYTES: u64 = 2 * 1024 * 1024;
const MAX_SEARCH_FILE_BYTES: u64 = 1024 * 1024;
const MAX_SEARCH_RESULTS: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryType {
    File,
    Directory,
    Symlink,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileEntry {
    pub path: String,
    #[serde(rename = "type")]
    pub kind: EntryType,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SearchLocation {
    Name,
    Content,
    Both,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SearchMatchKind {
    Name,
    Content,
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchMatch {
    pub path: String,
    #[serde(rename = "match")]
    pub kind: SearchMatchKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchResult {
    pub matches: Vec<SearchMatch>,
    pub truncated: bool,
}

#[derive(Clone)]
pub struct Workspace {
    root: PathBuf,
}

impl Workspace {
    pub fn new(root: &Path) -> Result<Self, String> {
        let absolute = if root.is_absolute() {
            root.to_path_buf()
        } else {
            std::env::current_dir()
                .map_err(|error| error.to_string())?
                .join(root)
        };
        let metadata = fs::metadata(&absolute)
            .map_err(|error| format!("Cannot access SANDBOX_ROOT: {error}"))?;
        if !metadata.is_dir() {
            return Err(format!(
                "SANDBOX_ROOT is not a directory: {}",
                absolute.display()
            ));
        }
        let real_root = fs::canonicalize(&absolute)
            .map_err(|error| format!("Cannot resolve SANDBOX_ROOT: {error}"))?;
        Ok(Self { root: real_root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn is_inside(&self, candidate: &Path) -> bool {
        candidate.strip_prefix(&self.root).is_ok()
    }

    fn relative_path(&self, candidate: &Path) -> String {
        candidate
            .strip_prefix(&self.root)
            .unwrap_or(candidate)
            .to_string_lossy()
            .replace('\\', "/")
    }

    pub fn resolve(&self, input: &str) -> Result<PathBuf, String> {
        if input.contains('\0') {
            return Err("Path contains a null byte.".to_string());
        }
        let input_path = Path::new(input);
        if input_path.is_absolute() {
            return Err(
                "Absolute paths are not allowed. Use a path relative to the sandbox root."
                    .to_string(),
            );
        }

        let components: Vec<Component> = input_path.components().collect();
        let mut current = self.root.clone();

        for (index, component) in components.iter().enumerate() {
            match component {
                Component::CurDir => continue,
                Component::ParentDir => {
                    return Err("Path escapes the sandbox root.".to_string());
                }
                Component::Normal(part) => {
                    let next = current.join(part);
                    match fs::symlink_metadata(&next) {
                        Ok(metadata) => {
                            if metadata.file_type().is_symlink() {
                                let real_target = fs::canonicalize(&next).map_err(|_| {
                                    "Symbolic link target cannot be resolved.".to_string()
                                })?;
                                if !self.is_inside(&real_target) {
                                    return Err(
                                        "Symbolic link escapes the sandbox root.".to_string()
                                    );
                                }
                                current = real_target;
                            } else {
                                current = next;
                            }
                        }
                        Err(error) if error.kind() == io::ErrorKind::NotFound => {
                            let mut result = next;
                            for remaining in &components[index + 1..] {
                                match remaining {
                                    Component::Normal(part) => result.push(part),
                                    Component::CurDir => {}
                                    _ => {
                                        return Err("Path escapes the sandbox root.".to_string());
                                    }
                                }
                            }
                            return Ok(result);
                        }
                        Err(error) => return Err(error.to_string()),
                    }
                }
                _ => return Err("Absolute paths are not allowed.".to_string()),
            }
        }

        Ok(current)
    }

    pub fn list(&self, input: &str, recursive: bool) -> Result<Vec<FileEntry>, String> {
        let directory = self.resolve(input)?;
        let metadata = fs::metadata(&directory).map_err(|error| error.to_string())?;
        if !metadata.is_dir() {
            return Err(format!("Not a directory: {input}"));
        }
        let mut entries = Vec::new();
        self.walk(&directory, recursive, &mut entries)?;
        entries.sort_by(|left, right| left.path.cmp(&right.path));
        Ok(entries)
    }

    fn walk(
        &self,
        current: &Path,
        recursive: bool,
        entries: &mut Vec<FileEntry>,
    ) -> Result<(), String> {
        for entry in fs::read_dir(current).map_err(|error| error.to_string())? {
            let entry = entry.map_err(|error| error.to_string())?;
            let path = entry.path();
            let file_type = entry.file_type().map_err(|error| error.to_string())?;
            let relative = self.relative_path(&path);
            if file_type.is_symlink() {
                entries.push(FileEntry {
                    path: relative,
                    kind: EntryType::Symlink,
                });
            } else if file_type.is_dir() {
                entries.push(FileEntry {
                    path: relative,
                    kind: EntryType::Directory,
                });
                if recursive {
                    self.walk(&path, recursive, entries)?;
                }
            } else if file_type.is_file() {
                entries.push(FileEntry {
                    path: relative,
                    kind: EntryType::File,
                });
            }
        }
        Ok(())
    }

    pub fn read_file(&self, input: &str) -> Result<String, String> {
        let file = self.resolve(input)?;
        let metadata = fs::metadata(&file).map_err(|error| error.to_string())?;
        if !metadata.is_file() {
            return Err(format!("Not a file: {input}"));
        }
        if metadata.len() > MAX_READ_BYTES {
            return Err(format!("File is larger than {MAX_READ_BYTES} bytes."));
        }
        fs::read_to_string(file).map_err(|error| error.to_string())
    }

    pub fn write_file(&self, input: &str, content: &str) -> Result<String, String> {
        let file = self.resolve(input)?;
        if let Some(parent) = file.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        fs::write(&file, content).map_err(|error| error.to_string())?;
        Ok(self.relative_path(&file))
    }

    pub fn edit_file(&self, input: &str, old: &str, new: &str) -> Result<String, String> {
        if old.is_empty() {
            return Err("oldString must not be empty.".to_string());
        }
        let current = self.read_file(input)?;
        let mut matches = current.match_indices(old);
        let Some((start, _)) = matches.next() else {
            return Err("oldString was not found.".to_string());
        };
        if matches.next().is_some() {
            return Err("oldString must occur exactly once in the file.".to_string());
        }
        let end = start + old.len();
        let updated = format!("{}{}{}", &current[..start], new, &current[end..]);
        self.write_file(input, &updated)
    }

    pub fn search(
        &self,
        query: &str,
        input: &str,
        search_in: SearchLocation,
        case_sensitive: bool,
    ) -> Result<SearchResult, String> {
        if query.is_empty() {
            return Err("query must not be empty.".to_string());
        }
        let target = self.resolve(input)?;
        let target_metadata = fs::metadata(&target).map_err(|error| error.to_string())?;
        let entries = if target_metadata.is_dir() {
            self.list(input, true)?
        } else {
            vec![FileEntry {
                path: self.relative_path(&target),
                kind: EntryType::File,
            }]
        };

        let needle = if case_sensitive {
            query.to_string()
        } else {
            query.to_lowercase()
        };
        let mut matches = Vec::new();
        let mut truncated = false;

        'outer: for entry in entries {
            if entry.kind != EntryType::File {
                continue;
            }

            if !matches!(search_in, SearchLocation::Content) {
                let searchable_name = if case_sensitive {
                    entry.path.clone()
                } else {
                    entry.path.to_lowercase()
                };
                if searchable_name.contains(&needle) {
                    matches.push(SearchMatch {
                        path: entry.path.clone(),
                        kind: SearchMatchKind::Name,
                        line: None,
                        text: None,
                    });
                    if matches.len() >= MAX_SEARCH_RESULTS {
                        truncated = true;
                        break 'outer;
                    }
                }
            }

            if matches!(search_in, SearchLocation::Name) {
                continue;
            }

            let file = self.resolve(&entry.path)?;
            let metadata = fs::metadata(&file).map_err(|error| error.to_string())?;
            if metadata.len() > MAX_SEARCH_FILE_BYTES {
                continue;
            }
            let bytes = fs::read(&file).map_err(|error| error.to_string())?;
            if bytes.contains(&0) {
                continue;
            }
            let content = String::from_utf8_lossy(&bytes).into_owned();
            let haystack = if case_sensitive {
                content.clone()
            } else {
                content.to_lowercase()
            };
            if !haystack.contains(&needle) {
                continue;
            }

            for (index, line) in content.lines().enumerate() {
                let searchable_line = if case_sensitive {
                    line.to_string()
                } else {
                    line.to_lowercase()
                };
                if searchable_line.contains(&needle) {
                    matches.push(SearchMatch {
                        path: entry.path.clone(),
                        kind: SearchMatchKind::Content,
                        line: Some(index + 1),
                        text: Some(line.chars().take(200).collect()),
                    });
                    if matches.len() >= MAX_SEARCH_RESULTS {
                        truncated = true;
                        break 'outer;
                    }
                }
            }
        }

        Ok(SearchResult { matches, truncated })
    }
}
