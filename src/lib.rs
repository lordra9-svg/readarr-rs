pub mod api;
pub mod bootstrap;
pub mod config;
pub mod db;
pub mod error;
pub mod media;
pub mod metadata;
pub mod models;
pub mod naming;
pub mod paths;
pub mod repositories;
pub mod services;
pub mod state;
pub mod url;

use axum::Router;
use tower_http::{cors::CorsLayer, trace::TraceLayer};

pub use state::AppState;

pub fn build_app(state: AppState) -> Router {
    Router::new()
        .route("/health", axum::routing::get(api::system::health))
        .nest("/api/v1", api::router())
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(state)
}
