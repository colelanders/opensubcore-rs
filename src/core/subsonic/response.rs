// !AI Generated!
use serde::Deserialize;

use crate::core::subsonic::error::{ErrorCode, SubsonicError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Ok,
    Failed,
}

/// Step 1: parse this first on every response. Ignores any payload children.
#[derive(Debug, Deserialize)]
#[serde(rename = "subsonic-response")]
pub struct Envelope {
    #[serde(rename = "@status")]
    pub status: Status,
    #[serde(rename = "@version")]
    pub version: String,
    pub error: Option<SubsonicError>,
}

impl Envelope {
    /// `Ok(version)` on success, `Err(server error)` on failure.
    pub fn into_result(self) -> Result<String, SubsonicError> {
        match (self.status, self.error) {
            (Status::Ok, _) => Ok(self.version),
            (Status::Failed, Some(e)) => Err(e),
            (Status::Failed, None) => Err(SubsonicError {
                code: ErrorCode::Generic,
                message: "failed without error element".into(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<subsonic-response xmlns="http://subsonic.org/restapi" status="failed" version="1.1.0">
   <error code="40" message="Wrong username or password"/>
</subsonic-response>"#;

    #[test]
    fn parses_wrong_credentials() {
        let env: Envelope = quick_xml::de::from_str(XML).unwrap();
        assert_eq!(env.status, Status::Failed);
        assert_eq!(env.version, "1.1.0");

        let err = env.into_result().unwrap_err();
        assert_eq!(err.code, ErrorCode::WrongCredentials);
        assert_eq!(err.message, "Wrong username or password");
    }
}
