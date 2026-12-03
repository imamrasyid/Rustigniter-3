use aes_gcm::{Aes256Gcm, KeyInit, Nonce, aead::Aead};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CiEncryptionError {
    InvalidKey,
    InvalidCiphertext,
}

#[derive(Clone)]
pub struct CiEncryption {
    key: [u8; 32],
}

impl CiEncryption {
    pub fn new(key: &[u8]) -> Result<Self, CiEncryptionError> {
        if key.len() != 32 {
            return Err(CiEncryptionError::InvalidKey);
        }
        let mut normalized = [0; 32];
        normalized.copy_from_slice(key);
        Ok(Self { key: normalized })
    }

    pub fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>, CiEncryptionError> {
        let cipher =
            Aes256Gcm::new_from_slice(&self.key).map_err(|_| CiEncryptionError::InvalidKey)?;
        let nonce_bytes: [u8; 12] = rand_nonce();
        let ciphertext = cipher
            .encrypt(Nonce::from_slice(&nonce_bytes), plaintext)
            .map_err(|_| CiEncryptionError::InvalidCiphertext)?;
        Ok([nonce_bytes.as_slice(), ciphertext.as_slice()].concat())
    }

    pub fn decrypt(&self, encrypted: &[u8]) -> Result<Vec<u8>, CiEncryptionError> {
        if encrypted.len() < 12 {
            return Err(CiEncryptionError::InvalidCiphertext);
        }
        let cipher =
            Aes256Gcm::new_from_slice(&self.key).map_err(|_| CiEncryptionError::InvalidKey)?;
        cipher
            .decrypt(Nonce::from_slice(&encrypted[..12]), &encrypted[12..])
            .map_err(|_| CiEncryptionError::InvalidCiphertext)
    }

    pub fn encrypt_string(&self, plaintext: &str) -> Result<Vec<u8>, CiEncryptionError> {
        self.encrypt(plaintext.as_bytes())
    }
    pub fn decrypt_string(&self, encrypted: &[u8]) -> Result<String, CiEncryptionError> {
        String::from_utf8(self.decrypt(encrypted)?)
            .map_err(|_| CiEncryptionError::InvalidCiphertext)
    }
}

fn rand_nonce() -> [u8; 12] {
    let uuid = uuid::Uuid::new_v4();
    let bytes = uuid.as_bytes();
    let mut nonce = [0; 12];
    nonce.copy_from_slice(&bytes[..12]);
    nonce
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_and_tamper_detection() {
        let encryption = CiEncryption::new(&[7; 32]).unwrap();
        let encrypted = encryption.encrypt_string("rahasia CI3").unwrap();
        assert_eq!(
            encryption.decrypt_string(&encrypted).unwrap(),
            "rahasia CI3"
        );
        let mut tampered = encrypted.clone();
        tampered[13] ^= 1;
        assert_eq!(
            encryption.decrypt_string(&tampered),
            Err(CiEncryptionError::InvalidCiphertext)
        );
        assert!(matches!(
            CiEncryption::new(&[0; 31]),
            Err(CiEncryptionError::InvalidKey)
        ));
    }
}
