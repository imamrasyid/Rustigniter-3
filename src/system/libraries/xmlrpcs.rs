//! Port of `system/libraries/Xmlrpcs.php`.

use std::collections::HashMap;

pub type XmlRpcHandler = fn(&[String]) -> Result<String, String>;

#[derive(Clone, Default)]
pub struct CiXmlRpcs {
    methods: HashMap<String, XmlRpcHandler>,
}

impl CiXmlRpcs {
    pub fn register(&mut self, name: impl Into<String>, handler: XmlRpcHandler) {
        self.methods.insert(name.into(), handler);
    }

    pub fn dispatch(&self, method: &str, params: &[String]) -> Result<String, String> {
        let handler = self
            .methods
            .get(method)
            .ok_or_else(|| format!("Method not found: {method}"))?;
        handler(params)
    }
}
