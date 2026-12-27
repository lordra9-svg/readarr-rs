use axum::Json;
use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use serde_json::{Value, json};

use crate::AppState;
use crate::api::dto::IndexerRequest;
use crate::error::ApiError;
use crate::models::IndexerResource;

pub async fn list(State(state): State<AppState>) -> Result<Json<Vec<IndexerResource>>, ApiError> {
    Ok(Json(state.indexers.list().await?))
}

pub async fn get(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<IndexerResource>, ApiError> {
    Ok(Json(state.indexers.get(id).await?))
}

#[allow(clippy::type_complexity)]
pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<IndexerRequest>,
) -> Result<
    (
        StatusCode,
        [(header::HeaderName, String); 1],
        Json<IndexerResource>,
    ),
    ApiError,
> {
    let indexer = state.indexers.create(input.into()).await?;
    let location = format!("/api/v1/indexer/{}", indexer.id);

    Ok((
        StatusCode::CREATED,
        [(header::LOCATION, location)],
        Json(indexer),
    ))
}

#[allow(clippy::type_complexity)]
pub async fn update(
    Path(id): Path<i64>,
    State(state): State<AppState>,
    Json(input): Json<IndexerRequest>,
) -> Result<
    (
        StatusCode,
        [(header::HeaderName, String); 1],
        Json<IndexerResource>,
    ),
    ApiError,
> {
    let indexer = state.indexers.update(id, input.into()).await?;
    let location = format!("/api/v1/indexer/{}", indexer.id);

    Ok((
        StatusCode::ACCEPTED,
        [(header::LOCATION, location)],
        Json(indexer),
    ))
}

pub async fn delete(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<Value>, ApiError> {
    state.indexers.delete(id).await?;

    Ok(Json(json!({})))
}

pub async fn schema(State(state): State<AppState>) -> Json<Vec<IndexerResource>> {
    Json(state.indexers.schema())
}

pub async fn test(
    State(state): State<AppState>,
    Json(input): Json<IndexerRequest>,
) -> Result<Json<IndexerResource>, ApiError> {
    Ok(Json(state.indexers.test(input.into()).await?))
}
