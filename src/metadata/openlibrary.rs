//! OpenLibrary metadata provider.
//!
//! OpenLibrary is keyless and free. Public catalog reads are limited to about
//! one request per second unidentified and three per second with a contact
//! User-Agent, so requests from one provider instance are throttled.

use std::time::Duration;

use async_trait::async_trait;
use serde::Deserialize;

use super::{MetadataEntityKind, MetadataError, MetadataProvider, MetadataSearchResult};

const DEFAULT_BASE_URL: &str = "https://openlibrary.org";
const DEFAULT_MIN_INTERVAL: Duration = Duration::from_millis(350);
const USER_AGENT: &str = "readarr-rs/0.1 (https://github.com/lordra9-svg/readarr-rs)";

pub struct OpenLibraryProvider {
    client: reqwest::Client,
    base_url: String,
    min_interval: Duration,
    last_request: tokio::sync::Mutex<Option<std::time::Instant>>,
}

impl OpenLibraryProvider {
    pub fn new(base_url: &str) -> Result<Self, reqwest::Error> {
        let client = reqwest::Client::builder().user_agent(USER_AGENT).build()?;

        Ok(Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
            min_interval: DEFAULT_MIN_INTERVAL,
            last_request: tokio::sync::Mutex::new(None),
        })
    }

    pub fn default_url() -> &'static str {
        DEFAULT_BASE_URL
    }

    async fn throttle(&self) {
        if self.min_interval.is_zero() {
            return;
        }

        let mut last_request = self.last_request.lock().await;

        if let Some(previous) = *last_request {
            let elapsed = previous.elapsed();

            if elapsed < self.min_interval {
                tokio::time::sleep(self.min_interval - elapsed).await;
            }
        }

        *last_request = Some(std::time::Instant::now());
    }

    async fn get_json<T: for<'de> Deserialize<'de>>(
        &self,
        url: String,
    ) -> Result<T, MetadataError> {
        self.throttle().await;

        let response = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|error| MetadataError::Request(error.to_string()))?
            .error_for_status()
            .map_err(|error| MetadataError::Request(error.to_string()))?;

        response
            .json::<T>()
            .await
            .map_err(|error| MetadataError::Request(error.to_string()))
    }
}

#[async_trait]
impl MetadataProvider for OpenLibraryProvider {
    fn name(&self) -> &'static str {
        "openlibrary"
    }

    fn is_configured(&self) -> bool {
        true
    }

    async fn search(&self, query: &str) -> Result<Vec<MetadataSearchResult>, MetadataError> {
        let mut url = reqwest::Url::parse(&format!("{}/search.json", self.base_url))
            .map_err(|error| MetadataError::Request(error.to_string()))?;

        url.query_pairs_mut()
            .append_pair("q", query)
            .append_pair("limit", "20")
            .append_pair(
                "fields",
                "key,title,author_name,author_key,first_publish_year",
            );

        let response: SearchResponse = self.get_json(url.to_string()).await?;

        Ok(parse_search_results(response))
    }

    async fn get_author(&self, foreign_id: &str) -> Result<MetadataSearchResult, MetadataError> {
        let id = strip_prefix(foreign_id, "ol:author:")
            .or_else(|| strip_prefix(foreign_id, "/authors/"))
            .unwrap_or(foreign_id);

        let url = format!("{}/authors/{id}.json", self.base_url);
        let author: AuthorResponse = self.get_json(url).await?;

        Ok(MetadataSearchResult {
            foreign_id: author_foreign_id(&author.key),
            title: author.name,
            author_name: None,
            kind: MetadataEntityKind::Author,
        })
    }

    async fn get_book(&self, foreign_id: &str) -> Result<MetadataSearchResult, MetadataError> {
        let id = strip_prefix(foreign_id, "ol:work:")
            .or_else(|| strip_prefix(foreign_id, "/works/"))
            .unwrap_or(foreign_id);

        let url = format!("{}/works/{id}.json", self.base_url);
        let work: WorkResponse = self.get_json(url).await?;

        let mut author_name = None;

        if let Some(author) = work.authors.first() {
            let author_id = strip_prefix(&author.author.key, "/authors/")
                .unwrap_or(&author.author.key)
                .to_string();

            if let Ok(author) = self.get_author(&author_id).await {
                author_name = Some(author.title);
            }
        }

        Ok(MetadataSearchResult {
            foreign_id: work_foreign_id(&work.key),
            title: work.title,
            author_name,
            kind: MetadataEntityKind::Book,
        })
    }
}

fn strip_prefix<'a>(value: &'a str, prefix: &str) -> Option<&'a str> {
    value.strip_prefix(prefix)
}

fn work_foreign_id(key: &str) -> String {
    format!(
        "ol:work:{}",
        strip_prefix(key, "/works/").unwrap_or(key).trim()
    )
}

fn author_foreign_id(key: &str) -> String {
    format!(
        "ol:author:{}",
        strip_prefix(key, "/authors/").unwrap_or(key).trim()
    )
}

fn parse_search_results(response: SearchResponse) -> Vec<MetadataSearchResult> {
    response
        .docs
        .into_iter()
        .filter(|doc| !doc.key.trim().is_empty() && !doc.title.trim().is_empty())
        .map(|doc| MetadataSearchResult {
            foreign_id: work_foreign_id(&doc.key),
            title: doc.title,
            author_name: doc.author_name.into_iter().next(),
            kind: MetadataEntityKind::Book,
        })
        .collect()
}

#[derive(Debug, Deserialize)]
struct SearchResponse {
    #[serde(default)]
    docs: Vec<SearchDoc>,
}

#[derive(Debug, Deserialize)]
struct SearchDoc {
    #[serde(default)]
    key: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    author_name: Vec<String>,
    #[allow(dead_code)]
    #[serde(default)]
    author_key: Vec<String>,
    #[allow(dead_code)]
    #[serde(default)]
    first_publish_year: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct AuthorResponse {
    key: String,
    name: String,
}

#[derive(Debug, Deserialize)]
struct WorkResponse {
    key: String,
    title: String,
    #[serde(default)]
    authors: Vec<WorkAuthor>,
}

#[derive(Debug, Deserialize)]
struct WorkAuthor {
    author: AuthorKey,
}

#[derive(Debug, Deserialize)]
struct AuthorKey {
    key: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_results_use_stable_work_ids() {
        let response: SearchResponse = serde_json::from_str(
            r#"{
                "docs": [
                    {
                        "key": "/works/OL893415W",
                        "title": "Dune",
                        "author_name": ["Frank Herbert"],
                        "author_key": ["OL79034A"],
                        "first_publish_year": 1965
                    },
                    {
                        "key": "",
                        "title": "Ignored"
                    }
                ]
            }"#,
        )
        .unwrap();

        let results = parse_search_results(response);

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].foreign_id, "ol:work:OL893415W");
        assert_eq!(results[0].title, "Dune");
        assert_eq!(results[0].author_name.as_deref(), Some("Frank Herbert"));
        assert!(matches!(results[0].kind, MetadataEntityKind::Book));
    }

    #[test]
    fn foreign_ids_round_trip() {
        assert_eq!(work_foreign_id("/works/OL1W"), "ol:work:OL1W");
        assert_eq!(work_foreign_id("OL1W"), "ol:work:OL1W");
        assert_eq!(author_foreign_id("/authors/OL2A"), "ol:author:OL2A");
        assert_eq!(author_foreign_id("OL2A"), "ol:author:OL2A");
    }
}
