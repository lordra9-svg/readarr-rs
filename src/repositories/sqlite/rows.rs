use sqlx::FromRow;

use crate::models::{Author, Book, Edition, Indexer};

#[derive(FromRow)]
pub struct UserRow {
    pub id: i64,
    pub identifier: String,
    pub username: String,
    pub password_hash: String,
}

#[derive(FromRow)]
pub struct AuthorRow {
    pub id: i64,
    pub foreign_author_id: String,
    pub name: String,
    pub sort_name: String,
    pub description: Option<String>,
    pub monitored: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl From<AuthorRow> for Author {
    fn from(row: AuthorRow) -> Self {
        Self {
            id: row.id,
            foreign_author_id: row.foreign_author_id,
            name: row.name,
            sort_name: row.sort_name,
            description: row.description,
            monitored: row.monitored,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(FromRow)]
pub struct BookRow {
    pub id: i64,
    pub foreign_book_id: String,
    pub author_id: i64,
    pub title: String,
    pub release_date: Option<String>,
    pub monitored: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl From<BookRow> for Book {
    fn from(row: BookRow) -> Self {
        Self {
            id: row.id,
            foreign_book_id: row.foreign_book_id,
            author_id: row.author_id,
            title: row.title,
            release_date: row.release_date,
            monitored: row.monitored,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(FromRow)]
pub struct EditionRow {
    pub id: i64,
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

#[derive(FromRow)]
pub struct IndexerRow {
    pub id: i64,
    pub name: String,
    pub implementation: String,
    pub config_contract: String,
    pub enable_rss: bool,
    pub enable_automatic_search: bool,
    pub enable_interactive_search: bool,
    pub priority: i64,
    pub download_client_id: i64,
    pub tags: String,
    pub fields: String,
    pub added: String,
    pub created_at: String,
    pub updated_at: String,
}

impl From<IndexerRow> for Indexer {
    fn from(row: IndexerRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            implementation: row.implementation,
            config_contract: row.config_contract,
            enable_rss: row.enable_rss,
            enable_automatic_search: row.enable_automatic_search,
            enable_interactive_search: row.enable_interactive_search,
            priority: row.priority,
            download_client_id: row.download_client_id,
            tags: serde_json::from_str(&row.tags).unwrap_or_default(),
            fields: serde_json::from_str(&row.fields).unwrap_or_default(),
            added: row.added,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

impl From<EditionRow> for Edition {
    fn from(row: EditionRow) -> Self {
        Self {
            id: row.id,
            book_id: row.book_id,
            foreign_edition_id: row.foreign_edition_id,
            title: row.title,
            isbn13: row.isbn13,
            asin: row.asin,
            format: row.format,
            language: row.language,
            publisher: row.publisher,
            page_count: row.page_count,
            monitored: row.monitored,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}
