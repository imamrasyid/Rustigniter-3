//! Port of `system/libraries/Xmlrpc.php`.

#[derive(Clone, Debug, Default)]
pub struct CiXmlRpc {
    server_url: String,
    method: String,
    params: Vec<String>,
}

impl CiXmlRpc {
    pub fn server(&mut self, url: impl Into<String>) {
        self.server_url = url.into();
    }

    pub fn method(&mut self, method: impl Into<String>) {
        self.method = method.into();
    }

    pub fn request(&mut self, params: Vec<String>) {
        self.params = params;
    }

    pub fn build_payload(&self) -> String {
        let params_xml: String = self
            .params
            .iter()
            .map(|p| format!("<param><value><string>{p}</string></value></param>"))
            .collect();
        format!(
            "<?xml version=\"1.0\"?><methodCall><methodName>{}</methodName><params>{params_xml}</params></methodCall>",
            self.method
        )
    }
}
