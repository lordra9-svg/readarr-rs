use std::sync::Arc;

use time::OffsetDateTime;

use crate::services::{AuthorService, BookService, MetadataService};

#[derive(Clone)]
pub struct AppState {
    pub authors: Arc<AuthorService>,
    pub books: Arc<BookService>,
    pub metadata: Arc<MetadataService>,
    pub started_at: OffsetDateTime,
}

impl AppState {
    pub fn new(
        authors: Arc<AuthorService>,
        books: Arc<BookService>,
        metadata: Arc<MetadataService>,
        started_at: OffsetDateTime,
    ) -> Self {
        Self {
            authors,
            books,
            metadata,
            started_at,
        }
    }
}
