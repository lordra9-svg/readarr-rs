pub mod api;
pub mod config;
pub mod db;
pub mod error;
pub mod metadata;
pub mod models;

use std::sync::Arc;

use axum::Router;
use chrono::{DateTime, Utc};
use sqlx::SqlitePool;
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::metadata::MetadataProvider;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub started_at: DateTime<Utc>,
    pub metadata: Arc<dyn MetadataProvider>,
}

pub fn build_app(state: AppState) -> Router {
    Router::new()
        .route("/health", axum::routing::get(api::system::health))
        .nest("/api/v1", api::router())
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(state)
}
