use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug)]
pub struct CiUploadConfig {
    pub upload_path: PathBuf,
    pub allowed_types: Vec<String>,
    pub allowed_mimes: Vec<String>,
    pub max_size_bytes: Option<u64>,
    pub overwrite: bool,
}

impl Default for CiUploadConfig {
    fn default() -> Self {
        Self {
            upload_path: PathBuf::from("uploads"),
            allowed_types: Vec::new(),
            allowed_mimes: Vec::new(),
            max_size_bytes: None,
            overwrite: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiUploadedFile {
    pub field: String,
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub content_type: Option<String>,
}

#[derive(Debug)]
pub enum CiUploadError {
    Io(io::Error),
    EmptyFilename,
    TypeNotAllowed,
    FileTooLarge,
}

impl From<io::Error> for CiUploadError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

pub struct CiUpload {
    config: CiUploadConfig,
    last_error: Option<String>,
}

impl CiUpload {
    pub fn new(config: CiUploadConfig) -> Self {
        Self {
            config,
            last_error: None,
        }
    }
    pub fn config(&self) -> &CiUploadConfig {
        &self.config
    }
    pub fn error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    pub fn save(
        &mut self,
        field: impl Into<String>,
        filename: &str,
        content_type: Option<String>,
        bytes: &[u8],
    ) -> Result<CiUploadedFile, CiUploadError> {
        self.last_error = None;
        let name = Path::new(filename)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_owned();
        if name.is_empty() {
            return self.fail(
                CiUploadError::EmptyFilename,
                "The uploaded filename is empty.",
            );
        }
        if self
            .config
            .max_size_bytes
            .is_some_and(|max| bytes.len() as u64 > max)
        {
            return self.fail(
                CiUploadError::FileTooLarge,
                "The uploaded file exceeds the maximum size.",
            );
        }
        if !self.config.allowed_types.is_empty() {
            let extension = Path::new(&name)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !self.config.allowed_types.iter().any(|allowed| {
                allowed
                    .trim_start_matches('.')
                    .eq_ignore_ascii_case(&extension)
            }) {
                return self.fail(
                    CiUploadError::TypeNotAllowed,
                    "The file type is not allowed.",
                );
            }
        }
        if !self.config.allowed_mimes.is_empty()
            && !content_type.as_deref().is_some_and(|mime| {
                self.config
                    .allowed_mimes
                    .iter()
                    .any(|allowed| allowed.eq_ignore_ascii_case(mime))
            })
        {
            return self.fail(
                CiUploadError::TypeNotAllowed,
                "The uploaded MIME type is not allowed.",
            );
        }
        fs::create_dir_all(&self.config.upload_path)?;
        let mut path = self.config.upload_path.join(&name);
        if path.exists() && !self.config.overwrite {
            path = unique_path(&path);
        }
        fs::write(&path, bytes)?;
        Ok(CiUploadedFile {
            field: field.into(),
            name: path.file_name().unwrap().to_string_lossy().into_owned(),
            path,
            size: bytes.len() as u64,
            content_type,
        })
    }

    fn fail<T>(&mut self, error: CiUploadError, message: &str) -> Result<T, CiUploadError> {
        self.last_error = Some(message.into());
        Err(error)
    }
}

fn unique_path(path: &Path) -> PathBuf {
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("file");
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| format!(".{s}"))
        .unwrap_or_default();
    (1..)
        .map(|n| path.with_file_name(format!("{stem}_{n}{ext}")))
        .find(|candidate| !candidate.exists())
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_and_saves_uploads() {
        let dir = std::env::temp_dir().join(format!("ci-upload-{}", uuid::Uuid::new_v4()));
        let mut upload = CiUpload::new(CiUploadConfig {
            upload_path: dir.clone(),
            allowed_types: vec!["txt".into()],
            allowed_mimes: vec!["text/plain".into()],
            max_size_bytes: Some(10),
            ..Default::default()
        });
        let file = upload
            .save(
                "userfile",
                "../note.txt",
                Some("text/plain".into()),
                b"hello",
            )
            .unwrap();
        assert_eq!(file.name, "note.txt");
        assert_eq!(fs::read(&file.path).unwrap(), b"hello");
        assert!(matches!(
            upload.save("userfile", "bad.exe", None, b"x"),
            Err(CiUploadError::TypeNotAllowed)
        ));
        assert!(matches!(
            upload.save(
                "userfile",
                "bad.txt",
                Some("application/octet-stream".into()),
                b"x"
            ),
            Err(CiUploadError::TypeNotAllowed)
        ));
        let _ = fs::remove_dir_all(dir);
    }
}
