use std::sync::Arc;

use time::OffsetDateTime;

use crate::services::{AuthService, AuthorService, BookService, IndexerService, MetadataService};

#[derive(Clone)]
pub struct AppState {
    pub authors: Arc<AuthorService>,
    pub books: Arc<BookService>,
    pub indexers: Arc<IndexerService>,
    pub metadata: Arc<MetadataService>,
    pub auth: Arc<AuthService>,
    pub started_at: OffsetDateTime,
}

impl AppState {
    pub fn new(
        authors: Arc<AuthorService>,
        books: Arc<BookService>,
        indexers: Arc<IndexerService>,
        metadata: Arc<MetadataService>,
        auth: Arc<AuthService>,
        started_at: OffsetDateTime,
    ) -> Self {
        Self {
            authors,
            books,
            indexers,
            metadata,
            auth,
            started_at,
        }
    }
}
