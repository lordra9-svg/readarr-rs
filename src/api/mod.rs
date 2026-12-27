pub mod auth;
pub mod authors;
pub mod books;
pub mod dto;
pub mod indexers;
pub mod metadata;
pub mod queue;
pub mod system;

use axum::Router;
use axum::routing::{get, post};

use crate::AppState;

pub fn public_router() -> Router<AppState> {
    Router::new()
        .route("/auth/status", get(auth::status))
        .route("/auth/setup", post(auth::setup))
        .route("/auth/login", post(auth::login))
        .route("/auth/logout", post(auth::logout))
}

pub fn protected_router() -> Router<AppState> {
    Router::new()
        .route("/auth/me", get(auth::me))
        .route("/system/status", get(system::status))
        .route("/system/health", get(system::health))
        .route("/author", get(authors::list).post(authors::create))
        .route(
            "/author/{id}",
            get(authors::get)
                .put(authors::update)
                .delete(authors::delete),
        )
        .route("/book", get(books::list).post(books::create))
        .route("/book/{id}", get(books::get).delete(books::delete))
        .route(
            "/book/{id}/edition",
            get(books::list_editions).post(books::create_edition),
        )
        .route("/indexer", get(indexers::list).post(indexers::create))
        .route("/indexer/schema", get(indexers::schema))
        .route("/indexer/test", post(indexers::test))
        .route(
            "/indexer/{id}",
            get(indexers::get)
                .put(indexers::update)
                .delete(indexers::delete),
        )
        .route("/metadata/search", get(metadata::search))
        .route("/metadata/status", get(metadata::status))
        .route("/queue", get(queue::list))
        .route("/queue/{id}", get(queue::get).post(queue::reject))
}
