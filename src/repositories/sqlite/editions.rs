use async_trait::async_trait;
use sqlx::SqlitePool;

use super::map_sqlx;
use super::rows::EditionRow;
use crate::models::Edition;
use crate::repositories::{EditionRepository, NewEdition, RepositoryError};

pub struct SqliteEditionRepository {
    pool: SqlitePool,
}

impl SqliteEditionRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl EditionRepository for SqliteEditionRepository {
    async fn list_for_book(&self, book_id: i64) -> Result<Vec<Edition>, RepositoryError> {
        let rows = sqlx::query_as::<_, EditionRow>(
            "SELECT id, book_id, foreign_edition_id, title, isbn13, asin, format, language, publisher, page_count, monitored, created_at, updated_at
             FROM editions WHERE book_id = ? ORDER BY id",
        )
        .bind(book_id)
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(rows.into_iter().map(Edition::from).collect())
    }

    async fn create(&self, edition: NewEdition) -> Result<Edition, RepositoryError> {
        let row = sqlx::query_as::<_, EditionRow>(
            "INSERT INTO editions (book_id, foreign_edition_id, title, isbn13, asin, format, language, publisher, page_count, monitored, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             RETURNING id, book_id, foreign_edition_id, title, isbn13, asin, format, language, publisher, page_count, monitored, created_at, updated_at",
        )
        .bind(edition.book_id)
        .bind(edition.foreign_edition_id)
        .bind(edition.title)
        .bind(edition.isbn13)
        .bind(edition.asin)
        .bind(edition.format)
        .bind(edition.language)
        .bind(edition.publisher)
        .bind(edition.page_count)
        .bind(edition.monitored)
        .bind(edition.created_at)
        .bind(edition.updated_at)
        .fetch_one(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.into())
    }
}
