use std::sync::Arc;

use time::OffsetDateTime;

use crate::services::{AuthService, AuthorService, BookService, MetadataService};

#[derive(Clone)]
pub struct AppState {
    pub authors: Arc<AuthorService>,
    pub books: Arc<BookService>,
    pub metadata: Arc<MetadataService>,
    pub auth: Arc<AuthService>,
    pub started_at: OffsetDateTime,
}

impl AppState {
    pub fn new(
        authors: Arc<AuthorService>,
        books: Arc<BookService>,
        metadata: Arc<MetadataService>,
        auth: Arc<AuthService>,
        started_at: OffsetDateTime,
    ) -> Self {
        Self {
            authors,
            books,
            metadata,
            auth,
            started_at,
        }
    }
}
