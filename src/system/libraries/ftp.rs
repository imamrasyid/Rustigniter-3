//! Port of `system/libraries/Ftp.php`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiFtpConfig {
    pub hostname: String,
    pub username: String,
    pub password: String,
    pub port: u16,
    pub passive: bool,
    pub debug: bool,
}

impl Default for CiFtpConfig {
    fn default() -> Self {
        Self {
            hostname: String::new(),
            username: String::new(),
            password: String::new(),
            port: 21,
            passive: true,
            debug: false,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct CiFtp {
    config: CiFtpConfig,
    connected: bool,
}

impl CiFtp {
    pub fn connect(&mut self, config: CiFtpConfig) -> Result<(), String> {
        if config.hostname.trim().is_empty() {
            return Err("ftp_unable_to_connect".into());
        }
        self.config = config;
        self.connected = true;
        Ok(())
    }

    pub fn is_connected(&self) -> bool {
        self.connected
    }

    pub fn close(&mut self) {
        self.connected = false;
    }
}
