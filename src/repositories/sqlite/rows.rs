use sqlx::FromRow;

use crate::models::{Author, Book, Edition};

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
