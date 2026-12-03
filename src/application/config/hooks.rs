//! Port of `application/config/hooks.php`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiHookDefinition {
    pub class: String,
    pub function: String,
    pub filename: String,
    pub filepath: String,
    pub params: Vec<String>,
}
