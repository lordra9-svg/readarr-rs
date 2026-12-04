use axum::Json;
use axum::extract::{Query, State};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::AppState;
use crate::error::ApiError;
use crate::services::metadata::MetadataStatus;

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    pub q: String,
}

pub async fn search(
    State(state): State<AppState>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<Value>, ApiError> {
    let results = state.metadata.search(&query.q).await?;

    Ok(Json(json!({ "results": results })))
}

pub async fn status(State(state): State<AppState>) -> Json<MetadataStatus> {
    Json(state.metadata.status())
}
