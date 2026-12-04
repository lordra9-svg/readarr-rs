use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;

use crate::AppState;
use crate::api::dto::{CreateBook, CreateEdition, ListBooksQuery};
use crate::error::ApiError;
use crate::models::{Book, BookDetail, Edition};

pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListBooksQuery>,
) -> Result<Json<Vec<Book>>, ApiError> {
    Ok(Json(state.books.list(query.author_id).await?))
}

pub async fn get(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<BookDetail>, ApiError> {
    Ok(Json(state.books.get(id).await?))
}

pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<CreateBook>,
) -> Result<(StatusCode, Json<Book>), ApiError> {
    let book = state.books.create(input.into()).await?;

    Ok((StatusCode::CREATED, Json(book)))
}

pub async fn delete(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<StatusCode, ApiError> {
    state.books.delete(id).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_editions(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<Vec<Edition>>, ApiError> {
    Ok(Json(state.books.list_editions(id).await?))
}

pub async fn create_edition(
    Path(id): Path<i64>,
    State(state): State<AppState>,
    Json(input): Json<CreateEdition>,
) -> Result<(StatusCode, Json<Edition>), ApiError> {
    let edition = state.books.create_edition(id, input.into()).await?;

    Ok((StatusCode::CREATED, Json(edition)))
}
