use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use uuid::Uuid;

use crate::AppState;
use crate::error::ApiError;
use crate::models::{Author, CreateAuthor, UpdateAuthor};

pub async fn list(State(state): State<AppState>) -> Result<Json<Vec<Author>>, ApiError> {
    let authors = sqlx::query_as::<_, Author>(
        "SELECT id, foreign_author_id, name, sort_name, description, monitored, created_at, updated_at
         FROM authors ORDER BY sort_name COLLATE NOCASE, name COLLATE NOCASE",
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(authors))
}

pub async fn get(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<Author>, ApiError> {
    Ok(Json(find_author(&state, id).await?))
}

pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<CreateAuthor>,
) -> Result<(StatusCode, Json<Author>), ApiError> {
    let name = input.name.trim();

    if name.is_empty() {
        return Err(ApiError::BadRequest("name is required".to_string()));
    }

    let foreign_author_id = input
        .foreign_author_id
        .unwrap_or_else(|| format!("local-author-{}", Uuid::new_v4()));
    let now = crate::now_rfc3339();

    let author = sqlx::query_as::<_, Author>(
        "INSERT INTO authors (foreign_author_id, name, sort_name, description, monitored, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)
         RETURNING id, foreign_author_id, name, sort_name, description, monitored, created_at, updated_at",
    )
    .bind(&foreign_author_id)
    .bind(name)
    .bind(sort_name(name))
    .bind(input.description)
    .bind(input.monitored.unwrap_or(true))
    .bind(&now)
    .bind(&now)
    .fetch_one(&state.pool)
    .await?;

    Ok((StatusCode::CREATED, Json(author)))
}

pub async fn update(
    Path(id): Path<i64>,
    State(state): State<AppState>,
    Json(input): Json<UpdateAuthor>,
) -> Result<Json<Author>, ApiError> {
    let existing = find_author(&state, id).await?;
    let name = input.name.unwrap_or(existing.name);
    let name = name.trim();

    if name.is_empty() {
        return Err(ApiError::BadRequest("name is required".to_string()));
    }

    let updated = sqlx::query_as::<_, Author>(
        "UPDATE authors
         SET name = ?, sort_name = ?, description = ?, monitored = ?, updated_at = ?
         WHERE id = ?
         RETURNING id, foreign_author_id, name, sort_name, description, monitored, created_at, updated_at",
    )
    .bind(name)
    .bind(sort_name(name))
    .bind(input.description.or(existing.description))
    .bind(input.monitored.unwrap_or(existing.monitored))
    .bind(crate::now_rfc3339())
    .bind(id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(updated))
}

pub async fn delete(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<StatusCode, ApiError> {
    let result = sqlx::query("DELETE FROM authors WHERE id = ?")
        .bind(id)
        .execute(&state.pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(ApiError::NotFound(format!("author {id}")));
    }

    Ok(StatusCode::NO_CONTENT)
}

async fn find_author(state: &AppState, id: i64) -> Result<Author, ApiError> {
    sqlx::query_as::<_, Author>(
        "SELECT id, foreign_author_id, name, sort_name, description, monitored, created_at, updated_at
         FROM authors WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::NotFound(format!("author {id}")))
}

fn sort_name(name: &str) -> String {
    if name.contains(',') {
        return name.to_string();
    }

    let mut parts: Vec<&str> = name.split_whitespace().collect();

    if parts.len() > 1 {
        let last = parts.pop().expect("checked length");
        format!("{last}, {}", parts.join(" "))
    } else {
        name.to_string()
    }
}
