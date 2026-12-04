use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;

use crate::AppState;
use crate::api::dto::{CreateAuthor, UpdateAuthor};
use crate::error::ApiError;
use crate::models::Author;

pub async fn list(State(state): State<AppState>) -> Result<Json<Vec<Author>>, ApiError> {
    Ok(Json(state.authors.list().await?))
}

pub async fn get(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<Author>, ApiError> {
    Ok(Json(state.authors.get(id).await?))
}

pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<CreateAuthor>,
) -> Result<(StatusCode, Json<Author>), ApiError> {
    let author = state.authors.create(input.into()).await?;

    Ok((StatusCode::CREATED, Json(author)))
}

pub async fn update(
    Path(id): Path<i64>,
    State(state): State<AppState>,
    Json(input): Json<UpdateAuthor>,
) -> Result<Json<Author>, ApiError> {
    Ok(Json(state.authors.update(id, input.into()).await?))
}

pub async fn delete(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<StatusCode, ApiError> {
    state.authors.delete(id).await?;

    Ok(StatusCode::NO_CONTENT)
}
