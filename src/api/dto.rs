use serde::Deserialize;

use crate::services::authors::{CreateAuthorInput, UpdateAuthorInput};
use crate::services::books::{CreateBookInput, CreateEditionInput};
use crate::services::indexers::IndexerInput;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAuthor {
    pub name: String,
    pub foreign_author_id: Option<String>,
    pub description: Option<String>,
    pub monitored: Option<bool>,
}

impl From<CreateAuthor> for CreateAuthorInput {
    fn from(value: CreateAuthor) -> Self {
        Self {
            name: value.name,
            foreign_author_id: value.foreign_author_id,
            description: value.description,
            monitored: value.monitored,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAuthor {
    pub name: Option<String>,
    pub description: Option<String>,
    pub monitored: Option<bool>,
}

impl From<UpdateAuthor> for UpdateAuthorInput {
    fn from(value: UpdateAuthor) -> Self {
        Self {
            name: value.name,
            description: value.description,
            monitored: value.monitored,
        }
    }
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

impl From<CreateBook> for CreateBookInput {
    fn from(value: CreateBook) -> Self {
        Self {
            author_id: value.author_id,
            title: value.title,
            foreign_book_id: value.foreign_book_id,
            release_date: value.release_date,
            monitored: value.monitored,
        }
    }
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

impl From<CreateEdition> for CreateEditionInput {
    fn from(value: CreateEdition) -> Self {
        Self {
            foreign_edition_id: value.foreign_edition_id,
            title: value.title,
            isbn13: value.isbn13,
            asin: value.asin,
            format: value.format,
            language: value.language,
            publisher: value.publisher,
            page_count: value.page_count,
            monitored: value.monitored,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListBooksQuery {
    pub author_id: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexerRequest {
    pub id: Option<i64>,
    pub name: Option<String>,
    pub implementation: Option<String>,
    pub config_contract: Option<String>,
    pub enable_rss: Option<bool>,
    pub enable_automatic_search: Option<bool>,
    pub enable_interactive_search: Option<bool>,
    pub priority: Option<i64>,
    pub download_client_id: Option<i64>,
    pub tags: Option<Vec<i64>>,
    pub fields: Option<serde_json::Value>,
}

impl From<IndexerRequest> for IndexerInput {
    fn from(value: IndexerRequest) -> Self {
        Self {
            id: value.id,
            name: value.name,
            implementation: value.implementation,
            config_contract: value.config_contract,
            enable_rss: value.enable_rss,
            enable_automatic_search: value.enable_automatic_search,
            enable_interactive_search: value.enable_interactive_search,
            priority: value.priority,
            download_client_id: value.download_client_id,
            tags: value.tags,
            fields: value.fields,
        }
    }
}
