// !AI GENERATED!
use std::fmt;

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct SubsonicError {
    #[serde(rename = "@code")]
    pub code: ErrorCode,
    #[serde(rename = "@message")]
    pub message: String,
}

impl fmt::Display for SubsonicError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "subsonic error {}: {}",
            u32::from(self.code),
            self.message
        )
    }
}

impl std::error::Error for SubsonicError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(from = "u32")]
pub enum ErrorCode {
    Generic,               // 0
    MissingParameter,      // 10
    ClientMustUpgrade,     // 20
    ServerMustUpgrade,     // 30
    WrongCredentials,      // 40
    TokenAuthNotSupported, // 41 (LDAP users)
    NotAuthorized,         // 50
    TrialExpired,          // 60
    NotFound,              // 70
    Unknown(u32),
}

impl From<u32> for ErrorCode {
    fn from(code: u32) -> Self {
        match code {
            0 => Self::Generic,
            10 => Self::MissingParameter,
            20 => Self::ClientMustUpgrade,
            30 => Self::ServerMustUpgrade,
            40 => Self::WrongCredentials,
            41 => Self::TokenAuthNotSupported,
            50 => Self::NotAuthorized,
            60 => Self::TrialExpired,
            70 => Self::NotFound,
            other => Self::Unknown(other),
        }
    }
}

impl From<ErrorCode> for u32 {
    fn from(code: ErrorCode) -> Self {
        match code {
            ErrorCode::Generic => 0,
            ErrorCode::MissingParameter => 10,
            ErrorCode::ClientMustUpgrade => 20,
            ErrorCode::ServerMustUpgrade => 30,
            ErrorCode::WrongCredentials => 40,
            ErrorCode::TokenAuthNotSupported => 41,
            ErrorCode::NotAuthorized => 50,
            ErrorCode::TrialExpired => 60,
            ErrorCode::NotFound => 70,
            ErrorCode::Unknown(n) => n,
        }
    }
}

impl SubsonicError {
    pub fn generic(message: impl Into<String>) -> Self {
        Self {
            code: ErrorCode::Generic,
            message: message.into(),
        }
    }
}

impl From<reqwest::Error> for SubsonicError {
    fn from(e: reqwest::Error) -> Self {
        Self::generic(e.to_string())
    }
}

impl From<quick_xml::DeError> for SubsonicError {
    fn from(e: quick_xml::DeError) -> Self {
        Self::generic(e.to_string())
    }
}
