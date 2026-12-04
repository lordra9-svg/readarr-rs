use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::Deserialize;
use uuid::Uuid;

use crate::AppState;
use crate::error::ApiError;
use crate::models::{Book, BookDetail, CreateBook, CreateEdition, Edition};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListBooksQuery {
    pub author_id: Option<i64>,
}

pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListBooksQuery>,
) -> Result<Json<Vec<Book>>, ApiError> {
    let books =
        match query.author_id {
            Some(author_id) => sqlx::query_as::<_, Book>(
                "SELECT id, foreign_book_id, author_id, title, release_date, monitored, created_at, updated_at
                 FROM books WHERE author_id = ? ORDER BY title COLLATE NOCASE",
            )
            .bind(author_id)
            .fetch_all(&state.pool)
            .await?,
            None => {
                sqlx::query_as::<_, Book>(
                    "SELECT id, foreign_book_id, author_id, title, release_date, monitored, created_at, updated_at
                     FROM books ORDER BY title COLLATE NOCASE",
                )
                .fetch_all(&state.pool)
                .await?
            }
        };

    Ok(Json(books))
}

pub async fn get(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<BookDetail>, ApiError> {
    let book = find_book(&state, id).await?;
    let editions = list_editions_for_book(&state, id).await?;

    Ok(Json(BookDetail { book, editions }))
}

pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<CreateBook>,
) -> Result<(StatusCode, Json<Book>), ApiError> {
    let title = input.title.trim();

    if title.is_empty() {
        return Err(ApiError::BadRequest("title is required".to_string()));
    }

    ensure_author_exists(&state, input.author_id).await?;

    let foreign_book_id = input
        .foreign_book_id
        .unwrap_or_else(|| format!("local-book-{}", Uuid::new_v4()));
    let now = crate::now_rfc3339();

    let book = sqlx::query_as::<_, Book>(
        "INSERT INTO books (foreign_book_id, author_id, title, release_date, monitored, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)
         RETURNING id, foreign_book_id, author_id, title, release_date, monitored, created_at, updated_at",
    )
    .bind(&foreign_book_id)
    .bind(input.author_id)
    .bind(title)
    .bind(input.release_date)
    .bind(input.monitored.unwrap_or(true))
    .bind(&now)
    .bind(&now)
    .fetch_one(&state.pool)
    .await?;

    Ok((StatusCode::CREATED, Json(book)))
}

pub async fn delete(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<StatusCode, ApiError> {
    let result = sqlx::query("DELETE FROM books WHERE id = ?")
        .bind(id)
        .execute(&state.pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(ApiError::NotFound(format!("book {id}")));
    }

    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_editions(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<Vec<Edition>>, ApiError> {
    ensure_book_exists(&state, id).await?;
    Ok(Json(list_editions_for_book(&state, id).await?))
}

pub async fn create_edition(
    Path(id): Path<i64>,
    State(state): State<AppState>,
    Json(input): Json<CreateEdition>,
) -> Result<(StatusCode, Json<Edition>), ApiError> {
    let book = find_book(&state, id).await?;
    let title = input.title.unwrap_or_else(|| book.title.clone());
    let title = title.trim();

    if title.is_empty() {
        return Err(ApiError::BadRequest("title is required".to_string()));
    }

    let foreign_edition_id = input
        .foreign_edition_id
        .unwrap_or_else(|| format!("local-edition-{}", Uuid::new_v4()));
    let now = crate::now_rfc3339();

    let edition = sqlx::query_as::<_, Edition>(
        "INSERT INTO editions (book_id, foreign_edition_id, title, isbn13, asin, format, language, publisher, page_count, monitored, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
         RETURNING id, book_id, foreign_edition_id, title, isbn13, asin, format, language, publisher, page_count, monitored, created_at, updated_at",
    )
    .bind(id)
    .bind(&foreign_edition_id)
    .bind(title)
    .bind(input.isbn13)
    .bind(input.asin)
    .bind(input.format)
    .bind(input.language)
    .bind(input.publisher)
    .bind(input.page_count)
    .bind(input.monitored.unwrap_or(false))
    .bind(&now)
    .bind(&now)
    .fetch_one(&state.pool)
    .await?;

    Ok((StatusCode::CREATED, Json(edition)))
}

async fn find_book(state: &AppState, id: i64) -> Result<Book, ApiError> {
    sqlx::query_as::<_, Book>(
        "SELECT id, foreign_book_id, author_id, title, release_date, monitored, created_at, updated_at
         FROM books WHERE id = ?",
    )
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("book {id}")))
}

async fn ensure_book_exists(state: &AppState, id: i64) -> Result<(), ApiError> {
    find_book(state, id).await.map(|_| ())
}

async fn ensure_author_exists(state: &AppState, id: i64) -> Result<(), ApiError> {
    let exists: Option<(i64,)> = sqlx::query_as("SELECT id FROM authors WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.pool)
        .await?;

    if exists.is_none() {
        return Err(ApiError::NotFound(format!("author {id}")));
    }

    Ok(())
}

async fn list_editions_for_book(state: &AppState, id: i64) -> Result<Vec<Edition>, ApiError> {
    Ok(sqlx::query_as::<_, Edition>(
        "SELECT id, book_id, foreign_edition_id, title, isbn13, asin, format, language, publisher, page_count, monitored, created_at, updated_at
         FROM editions WHERE book_id = ? ORDER BY id",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?)
}
