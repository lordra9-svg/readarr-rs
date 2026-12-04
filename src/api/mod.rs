pub mod authors;
pub mod books;
pub mod dto;
pub mod metadata;
pub mod queue;
pub mod system;

use axum::Router;
use axum::routing::get;

use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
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
        .route("/metadata/search", get(metadata::search))
        .route("/metadata/status", get(metadata::status))
        .route("/queue", get(queue::list))
        .route("/queue/{id}", get(queue::get).post(queue::reject))
}
