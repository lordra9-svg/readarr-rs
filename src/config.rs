use std::env;

use anyhow::{Context, Result};

#[derive(Clone, Debug)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub metadata_provider: String,
    pub openlibrary_url: String,
    pub api_key: Option<String>,
    pub secure_cookies: bool,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let host = env::var("READARR_RS_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port = env::var("READARR_RS_PORT")
            .ok()
            .map(|value| {
                value
                    .parse::<u16>()
                    .context("READARR_RS_PORT must be a number")
            })
            .transpose()?
            .unwrap_or(8787);
        let database_url = env::var("READARR_RS_DATABASE_URL")
            .unwrap_or_else(|_| "sqlite://data/readarr-rs.db?mode=rwc".to_string());
        let metadata_provider = env::var("READARR_RS_METADATA_PROVIDER")
            .unwrap_or_else(|_| "openlibrary".to_string())
            .to_ascii_lowercase();
        let openlibrary_url = env::var("READARR_RS_OPENLIBRARY_URL")
            .unwrap_or_else(|_| "https://openlibrary.org".to_string());
        let api_key = env::var("READARR_RS_API_KEY").ok();
        let secure_cookies = env::var("READARR_RS_SECURE_COOKIES")
            .map(|value| matches!(value.to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(false);

        if metadata_provider != "openlibrary" && metadata_provider != "none" {
            anyhow::bail!(
                "READARR_RS_METADATA_PROVIDER must be 'openlibrary' or 'none', got '{metadata_provider}'"
            );
        }

        Ok(Self {
            host,
            port,
            database_url,
            metadata_provider,
            openlibrary_url,
            api_key,
            secure_cookies,
        })
    }
}
