//! Port of `application/config/constants.php`.

pub const FILE_READ_MODE: u32 = 0o644;
pub const FILE_WRITE_MODE: u32 = 0o666;
pub const DIR_READ_MODE: u32 = 0o755;
pub const DIR_WRITE_MODE: u32 = 0o755;

pub const EXIT_SUCCESS: i32 = 0;
pub const EXIT_ERROR: i32 = 1;
pub const EXIT_CONFIG: i32 = 3;
pub const EXIT_UNKNOWN_FILE: i32 = 4;
pub const EXIT_UNKNOWN_CLASS: i32 = 5;
pub const EXIT_UNKNOWN_METHOD: i32 = 6;
pub const EXIT_USER_INPUT: i32 = 7;
pub const EXIT_DATABASE: i32 = 8;
pub const EXIT__AUTO_MIN: i32 = 9;
pub const EXIT__AUTO_MAX: i32 = 125;
