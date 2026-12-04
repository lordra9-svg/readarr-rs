use async_trait::async_trait;
use sqlx::SqlitePool;

use super::map_sqlx;
use super::rows::BookRow;
use crate::models::Book;
use crate::repositories::{BookRepository, NewBook, RepositoryError};

pub struct SqliteBookRepository {
    pool: SqlitePool,
}

impl SqliteBookRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl BookRepository for SqliteBookRepository {
    async fn list(&self, author_id: Option<i64>) -> Result<Vec<Book>, RepositoryError> {
        let rows = match author_id {
            Some(author_id) => {
                sqlx::query_as::<_, BookRow>(
                    "SELECT id, foreign_book_id, author_id, title, release_date, monitored, created_at, updated_at
                     FROM books WHERE author_id = ? ORDER BY title COLLATE NOCASE",
                )
                .bind(author_id)
                .fetch_all(&self.pool)
                .await
                .map_err(map_sqlx)?
            }
            None => {
                sqlx::query_as::<_, BookRow>(
                    "SELECT id, foreign_book_id, author_id, title, release_date, monitored, created_at, updated_at
                     FROM books ORDER BY title COLLATE NOCASE",
                )
                .fetch_all(&self.pool)
                .await
                .map_err(map_sqlx)?
            }
        };

        Ok(rows.into_iter().map(Book::from).collect())
    }

    async fn get(&self, id: i64) -> Result<Option<Book>, RepositoryError> {
        let row = sqlx::query_as::<_, BookRow>(
            "SELECT id, foreign_book_id, author_id, title, release_date, monitored, created_at, updated_at
             FROM books WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.map(Book::from))
    }

    async fn create(&self, book: NewBook) -> Result<Book, RepositoryError> {
        let row = sqlx::query_as::<_, BookRow>(
            "INSERT INTO books (foreign_book_id, author_id, title, release_date, monitored, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)
             RETURNING id, foreign_book_id, author_id, title, release_date, monitored, created_at, updated_at",
        )
        .bind(book.foreign_book_id)
        .bind(book.author_id)
        .bind(book.title)
        .bind(book.release_date)
        .bind(book.monitored)
        .bind(book.created_at)
        .bind(book.updated_at)
        .fetch_one(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.into())
    }

    async fn delete(&self, id: i64) -> Result<bool, RepositoryError> {
        let result = sqlx::query("DELETE FROM books WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(map_sqlx)?;

        Ok(result.rows_affected() > 0)
    }
}
