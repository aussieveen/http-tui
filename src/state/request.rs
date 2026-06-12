use serde::{Deserialize, Serialize};
use strum_macros::{Display, EnumIter};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumIter)]
pub enum HttpMethod {
    GET,
    POST,
    PUT,
    PATCH,
    DELETE,
}

impl HttpMethod {
    pub fn next(self) -> Self {
        match self {
            Self::GET => Self::POST,
            Self::POST => Self::PUT,
            Self::PUT => Self::PATCH,
            Self::PATCH => Self::DELETE,
            Self::DELETE => Self::GET,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Header {
    pub key: String,
    pub value: String,
}

impl Header {
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
        }
    }

    pub fn empty() -> Self {
        Self {
            key: String::new(),
            value: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedRequest {
    pub id: Uuid,
    pub name: String,
    pub method: HttpMethod,
    /// Path only, e.g. "/users/1". Prepend collection base_url when sending.
    pub path: String,
    pub headers: Vec<Header>,
    pub body: Option<String>,
    pub params: Vec<Header>,
}

impl SavedRequest {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            method: HttpMethod::GET,
            path: String::new(),
            headers: Vec::new(),
            body: None,
            params: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Collection {
    pub id: Uuid,
    pub name: String,
    pub base_url: String,
    pub requests: Vec<SavedRequest>,
}

impl Collection {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            base_url: String::new(),
            requests: Vec::new(),
        }
    }
}
