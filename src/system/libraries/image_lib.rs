//! Port of `system/libraries/Image_lib.php`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiImageConfig {
    pub source_image: String,
    pub new_image: String,
    pub width: u32,
    pub height: u32,
    pub maintain_ratio: bool,
    pub quality: u8,
}

impl Default for CiImageConfig {
    fn default() -> Self {
        Self {
            source_image: String::new(),
            new_image: String::new(),
            width: 0,
            height: 0,
            maintain_ratio: true,
            quality: 90,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct CiImageLib {
    config: CiImageConfig,
    errors: Vec<String>,
}

impl CiImageLib {
    pub fn initialize(&mut self, config: CiImageConfig) {
        self.config = config;
        self.errors.clear();
    }

    pub fn clear(&mut self) {
        self.config = CiImageConfig::default();
        self.errors.clear();
    }

    pub fn display_errors(&self) -> Vec<String> {
        self.errors.clone()
    }
}
