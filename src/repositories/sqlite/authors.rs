use async_trait::async_trait;
use sqlx::SqlitePool;

use super::map_sqlx;
use super::rows::AuthorRow;
use crate::models::Author;
use crate::repositories::{AuthorChanges, AuthorRepository, NewAuthor, RepositoryError};

pub struct SqliteAuthorRepository {
    pool: SqlitePool,
}

impl SqliteAuthorRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AuthorRepository for SqliteAuthorRepository {
    async fn list(&self) -> Result<Vec<Author>, RepositoryError> {
        let rows = sqlx::query_as::<_, AuthorRow>(
            "SELECT id, foreign_author_id, name, sort_name, description, monitored, created_at, updated_at
             FROM authors ORDER BY sort_name COLLATE NOCASE, name COLLATE NOCASE",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(rows.into_iter().map(Author::from).collect())
    }

    async fn get(&self, id: i64) -> Result<Option<Author>, RepositoryError> {
        let row = sqlx::query_as::<_, AuthorRow>(
            "SELECT id, foreign_author_id, name, sort_name, description, monitored, created_at, updated_at
             FROM authors WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.map(Author::from))
    }

    async fn create(&self, author: NewAuthor) -> Result<Author, RepositoryError> {
        let row = sqlx::query_as::<_, AuthorRow>(
            "INSERT INTO authors (foreign_author_id, name, sort_name, description, monitored, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)
             RETURNING id, foreign_author_id, name, sort_name, description, monitored, created_at, updated_at",
        )
        .bind(author.foreign_author_id)
        .bind(author.name)
        .bind(author.sort_name)
        .bind(author.description)
        .bind(author.monitored)
        .bind(author.created_at)
        .bind(author.updated_at)
        .fetch_one(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.into())
    }

    async fn update(
        &self,
        id: i64,
        changes: AuthorChanges,
    ) -> Result<Option<Author>, RepositoryError> {
        let row = sqlx::query_as::<_, AuthorRow>(
            "UPDATE authors
             SET name = ?, sort_name = ?, description = ?, monitored = ?, updated_at = ?
             WHERE id = ?
             RETURNING id, foreign_author_id, name, sort_name, description, monitored, created_at, updated_at",
        )
        .bind(changes.name)
        .bind(changes.sort_name)
        .bind(changes.description)
        .bind(changes.monitored)
        .bind(changes.updated_at)
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.map(Author::from))
    }

    async fn delete(&self, id: i64) -> Result<bool, RepositoryError> {
        let result = sqlx::query("DELETE FROM authors WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(map_sqlx)?;

        Ok(result.rows_affected() > 0)
    }
}
