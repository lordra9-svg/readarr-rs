use axum::Json;
use axum::extract::{Query, State};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::AppState;
use crate::error::ApiError;
use crate::metadata::MetadataError;

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    pub q: String,
}

pub async fn search(
    State(state): State<AppState>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<Value>, ApiError> {
    let term = query.q.trim();

    if term.is_empty() {
        return Err(ApiError::BadRequest("q is required".to_string()));
    }

    match state.metadata.search(term).await {
        Ok(results) => Ok(Json(json!({ "results": results }))),
        Err(MetadataError::NotConfigured) => Err(ApiError::NotImplemented(
            "metadata provider is not configured".to_string(),
        )),
        Err(error) => Err(ApiError::Internal(anyhow::anyhow!(error))),
    }
}

pub async fn status(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "configured": state.metadata.is_configured(),
        "provider": state.metadata.name(),
        "planned": true
    }))
}
