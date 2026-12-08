use std::sync::Arc;

use anyhow::Result;
use readarr_rs::bootstrap;
use readarr_rs::build_app;
use readarr_rs::config::Config;
use readarr_rs::db;
use readarr_rs::metadata::MetadataProvider;
use readarr_rs::metadata::UnconfiguredMetadataProvider;
use readarr_rs::metadata::openlibrary::OpenLibraryProvider;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,readarr_rs=debug".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env()?;
    let pool = db::connect(&config.database_url).await?;
    let metadata: Arc<dyn MetadataProvider> = match config.metadata_provider.as_str() {
        "openlibrary" => Arc::new(OpenLibraryProvider::new(&config.openlibrary_url)?),
        _ => Arc::new(UnconfiguredMetadataProvider),
    };
    let state = bootstrap::sqlite_state(
        pool,
        metadata,
        config.api_key.clone(),
        config.secure_cookies,
    );

    // Ensure the API key exists and is logged before serving requests.
    state.auth.api_key().await?;

    let app = build_app(state);
    let listener = tokio::net::TcpListener::bind((config.host.as_str(), config.port)).await?;

    tracing::info!(
        address = %format!("{}:{}", config.host, config.port),
        database = %config.database_url,
        "readarr-rs listening"
    );

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}
