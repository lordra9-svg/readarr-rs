use std::sync::Arc;

use sqlx::SqlitePool;
use time::OffsetDateTime;

use crate::metadata::MetadataProvider;
use crate::repositories::AuthorRepository;
use crate::repositories::auth::AuthRepository;
use crate::repositories::sqlite::{
    SqliteAuthRepository, SqliteAuthorRepository, SqliteBookRepository, SqliteEditionRepository,
};
use crate::services::{AuthService, AuthorService, BookService, MetadataService};
use crate::state::AppState;

pub fn sqlite_state(
    pool: SqlitePool,
    metadata: Arc<dyn MetadataProvider>,
    api_key: Option<String>,
    secure_cookies: bool,
) -> AppState {
    let author_repository: Arc<dyn AuthorRepository> =
        Arc::new(SqliteAuthorRepository::new(pool.clone()));
    let auth_repository: Arc<dyn AuthRepository> =
        Arc::new(SqliteAuthRepository::new(pool.clone()));
    let book_repository = Arc::new(SqliteBookRepository::new(pool.clone()));
    let edition_repository = Arc::new(SqliteEditionRepository::new(pool));

    let authors = Arc::new(AuthorService::new(author_repository.clone()));
    let books = Arc::new(BookService::new(
        book_repository,
        edition_repository,
        author_repository,
    ));
    let metadata = Arc::new(MetadataService::new(metadata));
    let auth = Arc::new(AuthService::new(auth_repository, api_key, secure_cookies));

    AppState::new(authors, books, metadata, auth, OffsetDateTime::now_utc())
}
