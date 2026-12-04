pub mod api;
pub mod config;
pub mod db;
pub mod error;
pub mod metadata;
pub mod models;

use std::sync::Arc;

use axum::Router;
use sqlx::SqlitePool;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::metadata::MetadataProvider;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub started_at: OffsetDateTime,
    pub metadata: Arc<dyn MetadataProvider>,
}

pub fn now_rfc3339() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_default()
}

pub fn build_app(state: AppState) -> Router {
    Router::new()
        .route("/health", axum::routing::get(api::system::health))
        .nest("/api/v1", api::router())
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(state)
}
