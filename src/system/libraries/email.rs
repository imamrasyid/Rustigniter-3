#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CiEmailError {
    MissingRecipient,
    InvalidAddress,
    HeaderInjection,
}

#[derive(Clone, Debug, Default)]
pub struct CiEmail {
    from: Option<String>,
    to: Vec<String>,
    cc: Vec<String>,
    subject: String,
    body: String,
    content_type: String,
}

impl CiEmail {
    pub fn new() -> Self {
        Self {
            content_type: "text/plain; charset=UTF-8".into(),
            ..Self::default()
        }
    }
    pub fn from(mut self, address: impl Into<String>) -> Result<Self, CiEmailError> {
        self.from = Some(validate_address(address.into())?);
        Ok(self)
    }
    pub fn to(mut self, address: impl Into<String>) -> Result<Self, CiEmailError> {
        self.to.push(validate_address(address.into())?);
        Ok(self)
    }
    pub fn cc(mut self, address: impl Into<String>) -> Result<Self, CiEmailError> {
        self.cc.push(validate_address(address.into())?);
        Ok(self)
    }
    pub fn subject(mut self, subject: impl Into<String>) -> Result<Self, CiEmailError> {
        self.subject = validate_header(subject.into())?;
        Ok(self)
    }
    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = body.into();
        self
    }
    pub fn html(mut self, body: impl Into<String>) -> Self {
        self.content_type = "text/html; charset=UTF-8".into();
        self.body = body.into();
        self
    }
    pub fn message(&self) -> Result<String, CiEmailError> {
        if self.to.is_empty() {
            return Err(CiEmailError::MissingRecipient);
        }
        let mut message = String::new();
        if let Some(from) = &self.from {
            message.push_str("From: ");
            message.push_str(from);
            message.push_str("\r\n");
        }
        message.push_str("To: ");
        message.push_str(&self.to.join(", "));
        message.push_str("\r\n");
        if !self.cc.is_empty() {
            message.push_str("Cc: ");
            message.push_str(&self.cc.join(", "));
            message.push_str("\r\n");
        }
        message.push_str("Subject: ");
        message.push_str(&self.subject);
        message.push_str("\r\nMIME-Version: 1.0\r\nContent-Type: ");
        message.push_str(&self.content_type);
        message.push_str("\r\n\r\n");
        message.push_str(&self.body);
        message.push_str("\r\n");
        Ok(message)
    }
}

fn validate_header(value: String) -> Result<String, CiEmailError> {
    if value.contains('\r') || value.contains('\n') {
        Err(CiEmailError::HeaderInjection)
    } else {
        Ok(value)
    }
}
fn validate_address(value: String) -> Result<String, CiEmailError> {
    let value = validate_header(value)?;
    let (local, domain) = value.rsplit_once('@').ok_or(CiEmailError::InvalidAddress)?;
    if local.is_empty() || domain.is_empty() || !domain.contains('.') {
        return Err(CiEmailError::InvalidAddress);
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builds_rfc_message_and_rejects_injection() {
        let message = CiEmail::new()
            .from("app@example.test")
            .unwrap()
            .to("user@example.test")
            .unwrap()
            .subject("Welcome")
            .unwrap()
            .body("Hello")
            .message()
            .unwrap();
        assert!(message.contains("From: app@example.test\r\n"));
        assert!(message.contains("Subject: Welcome\r\n"));
        assert!(message.ends_with("Hello\r\n"));
        assert!(matches!(
            CiEmail::new().subject("bad\r\nBcc: evil@example.test"),
            Err(CiEmailError::HeaderInjection)
        ));
        assert_eq!(
            CiEmail::new().body("x").message(),
            Err(CiEmailError::MissingRecipient)
        );
    }
}
