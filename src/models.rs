use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IndexerField {
    pub order: i64,
    pub name: String,
    #[serde(default)]
    pub value: serde_json::Value,
}

#[derive(Debug, Clone)]
pub struct Indexer {
    pub id: i64,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexerResource {
    pub id: i64,
    pub name: String,
    pub fields: Vec<IndexerField>,
    pub implementation_name: String,
    pub implementation: String,
    pub config_contract: String,
    pub info_link: String,
    pub tags: Vec<i64>,
    pub presets: Vec<serde_json::Value>,
    pub enable_rss: bool,
    pub enable_automatic_search: bool,
    pub enable_interactive_search: bool,
    pub supports_rss: bool,
    pub supports_search: bool,
    pub protocol: String,
    pub priority: i64,
    pub download_client_id: i64,
    pub added: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemStatus {
    pub app_name: &'static str,
    pub version: &'static str,
    pub started_at: String,
    pub database: &'static str,
}
