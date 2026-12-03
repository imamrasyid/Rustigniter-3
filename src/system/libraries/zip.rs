//! Port of `system/libraries/Zip.php`.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

#[derive(Clone, Debug, Default)]
pub struct CiZip {
    entries: BTreeMap<String, Vec<u8>>,
}

impl CiZip {
    pub fn add_data(&mut self, filepath: impl Into<String>, data: impl Into<Vec<u8>>) {
        self.entries.insert(filepath.into(), data.into());
    }

    pub fn read_file(&mut self, path: impl AsRef<Path>, preserve_filepath: bool) -> io::Result<()> {
        let p = path.as_ref();
        let data = fs::read(p)?;
        let name = if preserve_filepath {
            p.to_string_lossy().into_owned()
        } else {
            p.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| p.to_string_lossy().into_owned())
        };
        self.entries.insert(name, data);
        Ok(())
    }

    pub fn entry_names(&self) -> Vec<&str> {
        self.entries.keys().map(String::as_str).collect()
    }

    pub fn clear_data(&mut self) {
        self.entries.clear();
    }
}
