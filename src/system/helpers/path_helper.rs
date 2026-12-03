//! Port of `system/helpers/path_helper.php`.

use std::io;
use std::path::Path;

pub struct CiPath;

impl CiPath {
    /// Resolves a path to its canonical absolute form.
    /// If `check_existance` is true and the path does not exist, returns an `io::Error`.
    pub fn set_realpath(path: impl AsRef<Path>, check_existance: bool) -> io::Result<String> {
        let p = path.as_ref();
        if p.exists() {
            let canonical = p.canonicalize()?;
            Ok(canonical.to_string_lossy().into_owned())
        } else if check_existance {
            Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("Not a valid path: {}", p.display()),
            ))
        } else {
            Ok(p.to_string_lossy().into_owned())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_realpath_handles_existing_and_missing_paths() {
        let missing = std::env::temp_dir().join("ci_missing_path_xyz_123");
        assert!(CiPath::set_realpath(&missing, true).is_err());
        assert!(CiPath::set_realpath(&missing, false).is_ok());
        assert!(CiPath::set_realpath(std::env::temp_dir(), true).is_ok());
    }
}
