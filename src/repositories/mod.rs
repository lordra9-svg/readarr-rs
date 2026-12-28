use async_trait::async_trait;

use crate::models::{Author, Book, Edition, Indexer, IndexerField};

pub mod auth;
pub mod sqlite;

#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    #[error("not found")]
    NotFound,
    #[error("conflict")]
    Conflict,
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

pub struct NewAuthor {
    pub foreign_author_id: String,
    pub name: String,
    pub sort_name: String,
    pub description: Option<String>,
    pub monitored: bool,
    pub created_at: String,
    pub updated_at: String,
}

pub struct AuthorChanges {
    pub name: String,
    pub sort_name: String,
    pub description: Option<String>,
    pub monitored: bool,
    pub updated_at: String,
}

pub struct NewBook {
    pub foreign_book_id: String,
    pub author_id: i64,
    pub title: String,
    pub release_date: Option<String>,
    pub monitored: bool,
    pub created_at: String,
    pub updated_at: String,
}

pub struct NewEdition {
    pub book_id: i64,
    pub foreign_edition_id: String,
    pub title: String,
    pub isbn13: Option<String>,
    pub asin: Option<String>,
    pub format: Option<String>,
    pub language: Option<String>,
    pub publisher: Option<String>,
    pub page_count: Option<i64>,
    pub monitored: bool,
    pub created_at: String,
    pub updated_at: String,
}

pub struct NewIndexer {
    pub name: String,
    pub implementation: String,
    pub config_contract: String,
    pub enable_rss: bool,
    pub enable_automatic_search: bool,
    pub enable_interactive_search: bool,
    pub priority: i64,
    pub download_client_id: i64,
    pub tags: Vec<i64>,
    pub fields: Vec<IndexerField>,
    pub added: String,
    pub created_at: String,
    pub updated_at: String,
}

pub struct IndexerChanges {
    pub name: String,
    pub implementation: String,
    pub config_contract: String,
    pub enable_rss: bool,
    pub enable_automatic_search: bool,
    pub enable_interactive_search: bool,
    pub priority: i64,
    pub download_client_id: i64,
    pub tags: Vec<i64>,
    pub fields: Vec<IndexerField>,
    pub updated_at: String,
}

#[async_trait]
pub trait AuthorRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<Author>, RepositoryError>;
    async fn get(&self, id: i64) -> Result<Option<Author>, RepositoryError>;
    async fn create(&self, author: NewAuthor) -> Result<Author, RepositoryError>;
    async fn update(
        &self,
        id: i64,
        changes: AuthorChanges,
    ) -> Result<Option<Author>, RepositoryError>;
    async fn delete(&self, id: i64) -> Result<bool, RepositoryError>;
}

#[async_trait]
pub trait BookRepository: Send + Sync {
    async fn list(&self, author_id: Option<i64>) -> Result<Vec<Book>, RepositoryError>;
    async fn get(&self, id: i64) -> Result<Option<Book>, RepositoryError>;
    async fn create(&self, book: NewBook) -> Result<Book, RepositoryError>;
    async fn delete(&self, id: i64) -> Result<bool, RepositoryError>;
}

#[async_trait]
pub trait EditionRepository: Send + Sync {
    async fn list_for_book(&self, book_id: i64) -> Result<Vec<Edition>, RepositoryError>;
    async fn create(&self, edition: NewEdition) -> Result<Edition, RepositoryError>;
}

#[async_trait]
pub trait IndexerRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<Indexer>, RepositoryError>;
    async fn get(&self, id: i64) -> Result<Option<Indexer>, RepositoryError>;
    async fn find_by_name(&self, name: &str) -> Result<Option<Indexer>, RepositoryError>;
    async fn create(&self, indexer: NewIndexer) -> Result<Indexer, RepositoryError>;
    async fn update(
        &self,
        id: i64,
        changes: IndexerChanges,
        expected_fields: String,
        expected_updated_at: String,
    ) -> Result<Option<Indexer>, RepositoryError>;
    async fn delete(&self, id: i64) -> Result<bool, RepositoryError>;
}
