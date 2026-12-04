use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Author {
    pub id: i64,
    pub foreign_author_id: String,
    pub name: String,
    pub sort_name: String,
    pub description: Option<String>,
    pub monitored: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Book {
    pub id: i64,
    pub foreign_book_id: String,
    pub author_id: i64,
    pub title: String,
    pub release_date: Option<String>,
    pub monitored: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Edition {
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookDetail {
    pub book: Book,
    pub editions: Vec<Edition>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAuthor {
    pub name: String,
    pub foreign_author_id: Option<String>,
    pub description: Option<String>,
    pub monitored: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAuthor {
    pub name: Option<String>,
    pub description: Option<String>,
    pub monitored: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateBook {
    pub author_id: i64,
    pub title: String,
    pub foreign_book_id: Option<String>,
    pub release_date: Option<String>,
    pub monitored: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateEdition {
    pub foreign_edition_id: Option<String>,
    pub title: Option<String>,
    pub isbn13: Option<String>,
    pub asin: Option<String>,
    pub format: Option<String>,
    pub language: Option<String>,
    pub publisher: Option<String>,
    pub page_count: Option<i64>,
    pub monitored: Option<bool>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemStatus {
    pub app_name: &'static str,
    pub version: &'static str,
    pub started_at: String,
    pub database: &'static str,
}
