use std::sync::Arc;

use uuid::Uuid;

use super::ServiceError;
use super::now_rfc3339;
use crate::models::{Book, BookDetail, Edition};
use crate::repositories::{
    AuthorRepository, BookRepository, EditionRepository, NewBook, NewEdition,
};

pub struct CreateBookInput {
    pub author_id: i64,
    pub title: String,
    pub foreign_book_id: Option<String>,
    pub release_date: Option<String>,
    pub monitored: Option<bool>,
}

pub struct CreateEditionInput {
    pub foreign_edition_id: Option<String>,
    pub title: Option<String>,
    pub isbn13: Option<String>,
    pub asin: Option<String>,
    pub format: Option<String>,
    pub language: Option<String>,
    pub publisher: Option<String>,
    pub page_count: Option<i64>,
    pub monitored: Option<bool>,
}

pub struct BookService {
    books: Arc<dyn BookRepository>,
    editions: Arc<dyn EditionRepository>,
    authors: Arc<dyn AuthorRepository>,
}

impl BookService {
    pub fn new(
        books: Arc<dyn BookRepository>,
        editions: Arc<dyn EditionRepository>,
        authors: Arc<dyn AuthorRepository>,
    ) -> Self {
        Self {
            books,
            editions,
            authors,
        }
    }

    pub async fn list(&self, author_id: Option<i64>) -> Result<Vec<Book>, ServiceError> {
        Ok(self.books.list(author_id).await?)
    }

    pub async fn get(&self, id: i64) -> Result<BookDetail, ServiceError> {
        let book = self.find_book(id).await?;
        let editions = self.editions.list_for_book(id).await?;

        Ok(BookDetail { book, editions })
    }

    pub async fn create(&self, input: CreateBookInput) -> Result<Book, ServiceError> {
        let title = input.title.trim();

        if title.is_empty() {
            return Err(ServiceError::BadRequest("title is required".to_string()));
        }

        if self.authors.get(input.author_id).await?.is_none() {
            return Err(ServiceError::NotFound(format!(
                "author {}",
                input.author_id
            )));
        }

        let now = now_rfc3339();
        let book = NewBook {
            foreign_book_id: input
                .foreign_book_id
                .unwrap_or_else(|| format!("local-book-{}", Uuid::new_v4())),
            author_id: input.author_id,
            title: title.to_string(),
            release_date: input.release_date,
            monitored: input.monitored.unwrap_or(true),
            created_at: now.clone(),
            updated_at: now,
        };

        Ok(self.books.create(book).await?)
    }

    pub async fn delete(&self, id: i64) -> Result<(), ServiceError> {
        if !self.books.delete(id).await? {
            return Err(ServiceError::NotFound(format!("book {id}")));
        }

        Ok(())
    }

    pub async fn list_editions(&self, book_id: i64) -> Result<Vec<Edition>, ServiceError> {
        self.find_book(book_id).await?;
        Ok(self.editions.list_for_book(book_id).await?)
    }

    pub async fn create_edition(
        &self,
        book_id: i64,
        input: CreateEditionInput,
    ) -> Result<Edition, ServiceError> {
        let book = self.find_book(book_id).await?;
        let title = input.title.unwrap_or_else(|| book.title.clone());
        let title = title.trim();

        if title.is_empty() {
            return Err(ServiceError::BadRequest("title is required".to_string()));
        }

        let now = now_rfc3339();
        let edition = NewEdition {
            book_id,
            foreign_edition_id: input
                .foreign_edition_id
                .unwrap_or_else(|| format!("local-edition-{}", Uuid::new_v4())),
            title: title.to_string(),
            isbn13: input.isbn13,
            asin: input.asin,
            format: input.format,
            language: input.language,
            publisher: input.publisher,
            page_count: input.page_count,
            monitored: input.monitored.unwrap_or(false),
            created_at: now.clone(),
            updated_at: now,
        };

        Ok(self.editions.create(edition).await?)
    }

    async fn find_book(&self, id: i64) -> Result<Book, ServiceError> {
        self.books
            .get(id)
            .await?
            .ok_or_else(|| ServiceError::NotFound(format!("book {id}")))
    }
}
