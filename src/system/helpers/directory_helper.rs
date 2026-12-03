//! Port of `system/helpers/directory_helper.php`.

use std::fs;
use std::io;
use std::path::Path;

pub struct CiDirectory;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DirectoryEntry {
    File(String),
    Dir {
        name: String,
        children: Vec<DirectoryEntry>,
    },
}

impl CiDirectory {
    /// Maps a directory tree up to `directory_depth` (0 = unlimited).
    pub fn directory_map(
        source_dir: impl AsRef<Path>,
        directory_depth: usize,
        hidden: bool,
    ) -> io::Result<Vec<DirectoryEntry>> {
        Self::walk(source_dir.as_ref(), directory_depth, hidden, 1)
    }

    fn walk(
        dir: &Path,
        max_depth: usize,
        hidden: bool,
        current_depth: usize,
    ) -> io::Result<Vec<DirectoryEntry>> {
        let mut entries = Vec::new();
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if !hidden && name.starts_with('.') {
                continue;
            }
            let file_type = entry.file_type()?;
            if file_type.is_dir() {
                let children = if max_depth == 0 || current_depth < max_depth {
                    Self::walk(&entry.path(), max_depth, hidden, current_depth + 1)?
                } else {
                    Vec::new()
                };
                entries.push(DirectoryEntry::Dir { name, children });
            } else {
                entries.push(DirectoryEntry::File(name));
            }
        }
        Ok(entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_directory_respecting_hidden_and_depth() {
        let base = std::env::temp_dir().join(format!("ci_dir_map_{}", uuid::Uuid::new_v4()));
        let sub = base.join("sub");
        fs::create_dir_all(&sub).unwrap();
        fs::write(base.join("a.txt"), b"a").unwrap();
        fs::write(base.join(".hidden"), b"h").unwrap();
        fs::write(sub.join("b.txt"), b"b").unwrap();

        let mapped = CiDirectory::directory_map(&base, 0, false).unwrap();
        assert!(mapped.contains(&DirectoryEntry::File("a.txt".into())));
        assert!(!mapped.contains(&DirectoryEntry::File(".hidden".into())));
        assert!(mapped.contains(&DirectoryEntry::Dir {
            name: "sub".into(),
            children: vec![DirectoryEntry::File("b.txt".into())],
        }));

        let _ = fs::remove_dir_all(&base);
    }
}
