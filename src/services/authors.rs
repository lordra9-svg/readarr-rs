use std::sync::Arc;

use uuid::Uuid;

use super::ServiceError;
use super::now_rfc3339;
use crate::models::Author;
use crate::repositories::{AuthorChanges, AuthorRepository, NewAuthor};

pub struct CreateAuthorInput {
    pub name: String,
    pub foreign_author_id: Option<String>,
    pub description: Option<String>,
    pub monitored: Option<bool>,
}

pub struct UpdateAuthorInput {
    pub name: Option<String>,
    pub description: Option<String>,
    pub monitored: Option<bool>,
}

pub struct AuthorService {
    repository: Arc<dyn AuthorRepository>,
}

impl AuthorService {
    pub fn new(repository: Arc<dyn AuthorRepository>) -> Self {
        Self { repository }
    }

    pub async fn list(&self) -> Result<Vec<Author>, ServiceError> {
        Ok(self.repository.list().await?)
    }

    pub async fn get(&self, id: i64) -> Result<Author, ServiceError> {
        self.repository
            .get(id)
            .await?
            .ok_or_else(|| ServiceError::NotFound(format!("author {id}")))
    }

    pub async fn create(&self, input: CreateAuthorInput) -> Result<Author, ServiceError> {
        let name = input.name.trim();

        if name.is_empty() {
            return Err(ServiceError::BadRequest("name is required".to_string()));
        }

        let now = now_rfc3339();
        let author = NewAuthor {
            foreign_author_id: input
                .foreign_author_id
                .unwrap_or_else(|| format!("local-author-{}", Uuid::new_v4())),
            name: name.to_string(),
            sort_name: sort_name(name),
            description: input.description,
            monitored: input.monitored.unwrap_or(true),
            created_at: now.clone(),
            updated_at: now,
        };

        Ok(self.repository.create(author).await?)
    }

    pub async fn update(&self, id: i64, input: UpdateAuthorInput) -> Result<Author, ServiceError> {
        let existing = self.get(id).await?;
        let name = input.name.unwrap_or(existing.name);
        let name = name.trim();

        if name.is_empty() {
            return Err(ServiceError::BadRequest("name is required".to_string()));
        }

        let changes = AuthorChanges {
            name: name.to_string(),
            sort_name: sort_name(name),
            description: input.description.or(existing.description),
            monitored: input.monitored.unwrap_or(existing.monitored),
            updated_at: now_rfc3339(),
        };

        self.repository
            .update(id, changes)
            .await?
            .ok_or_else(|| ServiceError::NotFound(format!("author {id}")))
    }

    pub async fn delete(&self, id: i64) -> Result<(), ServiceError> {
        if !self.repository.delete(id).await? {
            return Err(ServiceError::NotFound(format!("author {id}")));
        }

        Ok(())
    }

    pub async fn exists(&self, id: i64) -> Result<bool, ServiceError> {
        Ok(self.repository.get(id).await?.is_some())
    }
}

pub(crate) fn sort_name(name: &str) -> String {
    if name.contains(',') {
        return name.to_string();
    }

    let mut parts: Vec<&str> = name.split_whitespace().collect();

    if parts.len() > 1 {
        let last = parts.pop().expect("checked length");
        format!("{last}, {}", parts.join(" "))
    } else {
        name.to_string()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicI64, Ordering};

    use async_trait::async_trait;

    use super::*;
    use crate::repositories::{AuthorChanges, AuthorRepository, NewAuthor, RepositoryError};

    #[derive(Default)]
    struct FakeAuthorRepository {
        authors: Mutex<Vec<Author>>,
        next_id: AtomicI64,
    }

    #[async_trait]
    impl AuthorRepository for FakeAuthorRepository {
        async fn list(&self) -> Result<Vec<Author>, RepositoryError> {
            Ok(self.authors.lock().unwrap().clone())
        }

        async fn get(&self, id: i64) -> Result<Option<Author>, RepositoryError> {
            Ok(self
                .authors
                .lock()
                .unwrap()
                .iter()
                .find(|author| author.id == id)
                .cloned())
        }

        async fn create(&self, author: NewAuthor) -> Result<Author, RepositoryError> {
            let id = self.next_id.fetch_add(1, Ordering::SeqCst) + 1;
            let author = Author {
                id,
                foreign_author_id: author.foreign_author_id,
                name: author.name,
                sort_name: author.sort_name,
                description: author.description,
                monitored: author.monitored,
                created_at: author.created_at,
                updated_at: author.updated_at,
            };

            self.authors.lock().unwrap().push(author.clone());
            Ok(author)
        }

        async fn update(
            &self,
            id: i64,
            changes: AuthorChanges,
        ) -> Result<Option<Author>, RepositoryError> {
            let mut authors = self.authors.lock().unwrap();
            let Some(author) = authors.iter_mut().find(|author| author.id == id) else {
                return Ok(None);
            };

            author.name = changes.name;
            author.sort_name = changes.sort_name;
            author.description = changes.description;
            author.monitored = changes.monitored;
            author.updated_at = changes.updated_at;

            Ok(Some(author.clone()))
        }

        async fn delete(&self, id: i64) -> Result<bool, RepositoryError> {
            let mut authors = self.authors.lock().unwrap();
            let before = authors.len();
            authors.retain(|author| author.id != id);
            Ok(authors.len() != before)
        }
    }

    fn service() -> AuthorService {
        AuthorService::new(Arc::new(FakeAuthorRepository::default()))
    }

    #[tokio::test]
    async fn create_uses_domain_rules_without_a_database() {
        let service = service();

        let author = service
            .create(CreateAuthorInput {
                name: "  Frank Herbert  ".to_string(),
                foreign_author_id: None,
                description: None,
                monitored: None,
            })
            .await
            .unwrap();

        assert_eq!(author.name, "Frank Herbert");
        assert_eq!(author.sort_name, "Herbert, Frank");
        assert!(author.foreign_author_id.starts_with("local-author-"));
        assert!(author.monitored);
    }

    #[tokio::test]
    async fn create_rejects_blank_names() {
        let service = service();

        let result = service
            .create(CreateAuthorInput {
                name: "   ".to_string(),
                foreign_author_id: None,
                description: None,
                monitored: None,
            })
            .await;

        assert!(matches!(result, Err(ServiceError::BadRequest(_))));
    }

    #[tokio::test]
    async fn update_merges_existing_fields() {
        let service = service();

        let created = service
            .create(CreateAuthorInput {
                name: "Frank Herbert".to_string(),
                foreign_author_id: Some("author-1".to_string()),
                description: Some("Dune author".to_string()),
                monitored: Some(true),
            })
            .await
            .unwrap();

        let updated = service
            .update(
                created.id,
                UpdateAuthorInput {
                    name: Some("Frank Patrick Herbert".to_string()),
                    description: None,
                    monitored: Some(false),
                },
            )
            .await
            .unwrap();

        assert_eq!(updated.name, "Frank Patrick Herbert");
        assert_eq!(updated.description.as_deref(), Some("Dune author"));
        assert!(!updated.monitored);
    }
}
