//! Port of `system/libraries/Encrypt.php` (legacy CI3 wrapper around `CiEncryption`).

use crate::system::libraries::encryption::{CiEncryption, CiEncryptionError};

#[derive(Clone)]
pub struct CiEncrypt {
    inner: CiEncryption,
}

impl CiEncrypt {
    pub fn with_key(key: &str) -> Result<Self, CiEncryptionError> {
        Ok(Self {
            inner: CiEncryption::new(key.as_bytes())?,
        })
    }

    pub fn encode(&self, data: &[u8]) -> Result<Vec<u8>, CiEncryptionError> {
        self.inner.encrypt(data)
    }

    pub fn decode(&self, data: &[u8]) -> Result<Vec<u8>, CiEncryptionError> {
        self.inner.decrypt(data)
    }
}
