use async_trait::async_trait;
use serde::{Deserialize, Serialize};

pub mod openlibrary;

#[derive(Debug, thiserror::Error)]
pub enum MetadataError {
    #[error("metadata provider is not configured")]
    NotConfigured,
    #[error("metadata request failed: {0}")]
    Request(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MetadataSearchResult {
    pub foreign_id: String,
    pub title: String,
    pub author_name: Option<String>,
    pub kind: MetadataEntityKind,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MetadataEntityKind {
    Author,
    Book,
}

#[async_trait]
pub trait MetadataProvider: Send + Sync {
    fn name(&self) -> &'static str {
        "unconfigured"
    }

    fn is_configured(&self) -> bool {
        false
    }

    async fn search(&self, query: &str) -> Result<Vec<MetadataSearchResult>, MetadataError>;
    async fn get_author(&self, foreign_id: &str) -> Result<MetadataSearchResult, MetadataError>;
    async fn get_book(&self, foreign_id: &str) -> Result<MetadataSearchResult, MetadataError>;
}

pub struct UnconfiguredMetadataProvider;

#[async_trait]
impl MetadataProvider for UnconfiguredMetadataProvider {
    async fn search(&self, _query: &str) -> Result<Vec<MetadataSearchResult>, MetadataError> {
        Err(MetadataError::NotConfigured)
    }

    async fn get_author(&self, _foreign_id: &str) -> Result<MetadataSearchResult, MetadataError> {
        Err(MetadataError::NotConfigured)
    }

    async fn get_book(&self, _foreign_id: &str) -> Result<MetadataSearchResult, MetadataError> {
        Err(MetadataError::NotConfigured)
    }
}
