pub mod auth;
pub mod authors;
pub mod books;
pub mod indexers;
pub mod metadata;

pub use auth::{AuthService, AuthStatus, AuthUser};
pub use authors::AuthorService;
pub use books::BookService;
pub use indexers::{IndexerInput, IndexerService};
pub use metadata::MetadataService;

use serde::Serialize;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::repositories::RepositoryError;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationError {
    pub property_name: String,
    pub error_message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attempted_value: Option<serde_json::Value>,
    pub severity: &'static str,
}

impl ValidationError {
    pub fn new(property_name: impl Into<String>, error_message: impl Into<String>) -> Self {
        Self {
            property_name: property_name.into(),
            error_message: error_message.into(),
            attempted_value: None,
            severity: "error",
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("bad request: {0}")]
    BadRequest(String),
    #[error("validation failed")]
    Validation(Vec<ValidationError>),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("not implemented: {0}")]
    NotImplemented(String),
    #[error("unauthorized: {0}")]
    Unauthorized(String),
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

impl From<RepositoryError> for ServiceError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::NotFound => Self::NotFound("record not found".to_string()),
            RepositoryError::Conflict => Self::Conflict("record already exists".to_string()),
            RepositoryError::Internal(error) => Self::Internal(error),
        }
    }
}

pub fn now_rfc3339() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_default()
}
