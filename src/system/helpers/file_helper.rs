use std::{
    fs, io,
    path::{Path, PathBuf},
    time::SystemTime,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiFileInfo {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub is_dir: bool,
}

#[derive(Debug)]
pub enum CiFileError {
    Io(io::Error),
}
impl From<io::Error> for CiFileError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

#[derive(Clone, Debug, Default)]
pub struct CiFile;
impl CiFile {
    pub fn read(path: impl AsRef<Path>) -> Result<String, CiFileError> {
        Ok(fs::read_to_string(path)?)
    }
    pub fn write(path: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> Result<(), CiFileError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, contents)?;
        Ok(())
    }
    pub fn append(path: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> Result<(), CiFileError> {
        use std::io::Write;
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;
        file.write_all(contents.as_ref())?;
        Ok(())
    }
    pub fn info(path: impl AsRef<Path>) -> Result<CiFileInfo, CiFileError> {
        let path = path.as_ref().to_path_buf();
        let metadata = fs::metadata(&path)?;
        Ok(CiFileInfo {
            name: path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            path,
            size: metadata.len(),
            modified: metadata.modified().ok(),
            is_dir: metadata.is_dir(),
        })
    }
    pub fn filenames(path: impl AsRef<Path>) -> Result<Vec<PathBuf>, CiFileError> {
        let mut files = fs::read_dir(path)?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.is_file())
            .collect::<Vec<_>>();
        files.sort();
        Ok(files)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_writes_appends_and_lists() {
        let dir = std::env::temp_dir().join(format!("ci-file-{}", uuid::Uuid::new_v4()));
        let path = dir.join("nested").join("note.txt");
        CiFile::write(&path, "one").unwrap();
        CiFile::append(&path, " two").unwrap();
        assert_eq!(CiFile::read(&path).unwrap(), "one two");
        assert_eq!(CiFile::info(&path).unwrap().size, 7);
        assert_eq!(
            CiFile::filenames(path.parent().unwrap()).unwrap(),
            vec![path.clone()]
        );
        let _ = fs::remove_dir_all(dir);
    }
}
