use std::collections::HashSet;
use std::sync::Arc;

use serde_json::Value;

use super::{ServiceError, ValidationError, now_rfc3339};
use crate::models::{Indexer, IndexerField, IndexerResource};
use crate::repositories::{IndexerChanges, IndexerRepository, NewIndexer, RepositoryError};

const MASKED_SECRET: &str = "********";

#[derive(Debug, Default)]
pub struct IndexerInput {
    pub id: Option<i64>,
    pub name: Option<String>,
    pub implementation: Option<String>,
    pub config_contract: Option<String>,
    pub enable_rss: Option<bool>,
    pub enable_automatic_search: Option<bool>,
    pub enable_interactive_search: Option<bool>,
    pub priority: Option<i64>,
    pub download_client_id: Option<i64>,
    pub tags: Option<Vec<i64>>,
    pub fields: Option<Value>,
}

struct ResolvedIndexer {
    name: String,
    implementation: String,
    config_contract: String,
    enable_rss: bool,
    enable_automatic_search: bool,
    enable_interactive_search: bool,
    priority: i64,
    download_client_id: i64,
    tags: Vec<i64>,
    fields: Vec<IndexerField>,
}

impl ResolvedIndexer {
    fn into_resource(self, id: i64, added: String) -> IndexerResource {
        let protocol = protocol_for(&self.implementation, &self.config_contract).to_string();
        let fields = mask_fields(&self.fields);

        IndexerResource {
            id,
            name: self.name,
            fields,
            implementation_name: self.implementation.clone(),
            implementation: self.implementation,
            config_contract: self.config_contract,
            info_link: String::new(),
            tags: self.tags,
            presets: Vec::new(),
            enable_rss: self.enable_rss,
            enable_automatic_search: self.enable_automatic_search,
            enable_interactive_search: self.enable_interactive_search,
            supports_rss: true,
            supports_search: true,
            protocol,
            priority: self.priority,
            download_client_id: self.download_client_id,
            added,
        }
    }
}

pub struct IndexerService {
    repository: Arc<dyn IndexerRepository>,
}

impl IndexerService {
    pub fn new(repository: Arc<dyn IndexerRepository>) -> Self {
        Self { repository }
    }

    pub async fn list(&self) -> Result<Vec<IndexerResource>, ServiceError> {
        let indexers = self.repository.list().await?;
        Ok(indexers.iter().map(to_resource).collect())
    }

    pub async fn get(&self, id: i64) -> Result<IndexerResource, ServiceError> {
        let indexer = self
            .repository
            .get(id)
            .await?
            .ok_or_else(|| ServiceError::NotFound(format!("indexer {id}")))?;
        Ok(to_resource(&indexer))
    }

    pub async fn create(&self, input: IndexerInput) -> Result<IndexerResource, ServiceError> {
        let resolved = resolve_create(&input)?;

        let mut errors = Vec::new();
        self.ensure_unique_name(&resolved.name, None, &mut errors)
            .await?;
        if !errors.is_empty() {
            return Err(ServiceError::Validation(errors));
        }

        let now = now_rfc3339();
        let indexer = NewIndexer {
            name: resolved.name,
            implementation: resolved.implementation,
            config_contract: resolved.config_contract,
            enable_rss: resolved.enable_rss,
            enable_automatic_search: resolved.enable_automatic_search,
            enable_interactive_search: resolved.enable_interactive_search,
            priority: resolved.priority,
            download_client_id: resolved.download_client_id,
            tags: resolved.tags,
            fields: resolved.fields,
            added: now.clone(),
            created_at: now.clone(),
            updated_at: now,
        };

        let created = match self.repository.create(indexer).await {
            Ok(created) => created,
            Err(RepositoryError::Conflict) => {
                return Err(ServiceError::Validation(vec![ValidationError::new(
                    "name",
                    "Name is already in use",
                )]));
            }
            Err(error) => return Err(error.into()),
        };

        Ok(to_resource(&created))
    }

    pub async fn update(
        &self,
        id: i64,
        input: IndexerInput,
    ) -> Result<IndexerResource, ServiceError> {
        const MAX_ATTEMPTS: usize = 5;

        for attempt in 0..MAX_ATTEMPTS {
            let existing = self
                .repository
                .get(id)
                .await?
                .ok_or_else(|| ServiceError::NotFound(format!("indexer {id}")))?;
            let resolved = resolve_update(&existing, &input)?;

            let mut errors = Vec::new();
            self.ensure_unique_name(&resolved.name, Some(id), &mut errors)
                .await?;
            if !errors.is_empty() {
                return Err(ServiceError::Validation(errors));
            }

            let expected_fields = serde_json::to_string(&existing.fields).map_err(|error| {
                ServiceError::Internal(anyhow::anyhow!("serializing indexer fields: {error}"))
            })?;
            let changes = IndexerChanges {
                name: resolved.name,
                implementation: resolved.implementation,
                config_contract: resolved.config_contract,
                enable_rss: resolved.enable_rss,
                enable_automatic_search: resolved.enable_automatic_search,
                enable_interactive_search: resolved.enable_interactive_search,
                priority: resolved.priority,
                download_client_id: resolved.download_client_id,
                tags: resolved.tags,
                fields: resolved.fields,
                updated_at: now_rfc3339(),
            };

            match self
                .repository
                .update(id, changes, expected_fields, existing.updated_at.clone())
                .await
            {
                Ok(Some(updated)) => return Ok(to_resource(&updated)),
                Ok(None) => {
                    if self.repository.get(id).await?.is_none() {
                        return Err(ServiceError::NotFound(format!("indexer {id}")));
                    }
                    if attempt + 1 == MAX_ATTEMPTS {
                        return Err(ServiceError::Conflict(
                            "indexer was changed concurrently; retry the update".to_string(),
                        ));
                    }
                }
                Err(RepositoryError::Conflict) => {
                    return Err(ServiceError::Validation(vec![ValidationError::new(
                        "name",
                        "Name is already in use",
                    )]));
                }
                Err(error) => return Err(error.into()),
            }
        }

        Err(ServiceError::Conflict(
            "indexer was changed concurrently; retry the update".to_string(),
        ))
    }

    pub async fn delete(&self, id: i64) -> Result<(), ServiceError> {
        if !self.repository.delete(id).await? {
            return Err(ServiceError::NotFound(format!("indexer {id}")));
        }

        Ok(())
    }

    pub async fn test(&self, input: IndexerInput) -> Result<IndexerResource, ServiceError> {
        let existing = match input.id {
            Some(id) if id > 0 => self.repository.get(id).await?,
            _ => None,
        };

        if let Some(existing) = existing {
            let resolved = resolve_update(&existing, &input)?;

            let mut errors = Vec::new();
            self.ensure_unique_name(&resolved.name, Some(existing.id), &mut errors)
                .await?;
            if !errors.is_empty() {
                return Err(ServiceError::Validation(errors));
            }

            Ok(resolved.into_resource(existing.id, existing.added))
        } else {
            let output_id = input.id.unwrap_or(0);
            let resolved = resolve_create(&input)?;

            let mut errors = Vec::new();
            self.ensure_unique_name(&resolved.name, None, &mut errors)
                .await?;
            if !errors.is_empty() {
                return Err(ServiceError::Validation(errors));
            }

            Ok(resolved.into_resource(output_id, now_rfc3339()))
        }
    }

    pub fn schema(&self) -> Vec<IndexerResource> {
        vec![
            schema_template("Newznab", "usenet"),
            schema_template("Torznab", "torrent"),
        ]
    }

    async fn ensure_unique_name(
        &self,
        name: &str,
        exclude_id: Option<i64>,
        errors: &mut Vec<ValidationError>,
    ) -> Result<(), ServiceError> {
        if name.is_empty() {
            return Ok(());
        }

        if let Some(existing) = self.repository.find_by_name(name).await?
            && Some(existing.id) != exclude_id
        {
            errors.push(ValidationError::new("name", "Name is already in use"));
        }

        Ok(())
    }
}

fn resolve_create(input: &IndexerInput) -> Result<ResolvedIndexer, ServiceError> {
    let mut errors = Vec::new();

    let name = validated_name(input.name.as_deref(), None, &mut errors);
    let implementation =
        validated_implementation(input.implementation.as_deref(), None, &mut errors);
    let config_contract = validated_config_contract(
        input.config_contract.as_deref(),
        &implementation,
        None,
        &mut errors,
    );
    let priority = validated_priority(input.priority, 25, &mut errors);
    let tags = validated_tags(input.tags.clone(), Vec::new(), &mut errors);
    let fields = match &input.fields {
        Some(raw) => {
            let parsed = parse_fields(raw, &mut errors);
            resolve_secret_fields(parsed, None, &mut errors)
        }
        None => Vec::new(),
    };

    if !errors.is_empty() {
        return Err(ServiceError::Validation(errors));
    }

    Ok(ResolvedIndexer {
        name,
        implementation,
        config_contract,
        enable_rss: input.enable_rss.unwrap_or(true),
        enable_automatic_search: input.enable_automatic_search.unwrap_or(true),
        enable_interactive_search: input.enable_interactive_search.unwrap_or(true),
        priority,
        download_client_id: input.download_client_id.unwrap_or(0),
        tags,
        fields,
    })
}

fn resolve_update(
    existing: &Indexer,
    input: &IndexerInput,
) -> Result<ResolvedIndexer, ServiceError> {
    let mut errors = Vec::new();

    let name = validated_name(input.name.as_deref(), Some(&existing.name), &mut errors);
    let implementation = validated_implementation(
        input.implementation.as_deref(),
        Some(&existing.implementation),
        &mut errors,
    );
    let config_contract = validated_config_contract(
        input.config_contract.as_deref(),
        &implementation,
        Some(&existing.config_contract),
        &mut errors,
    );
    let priority = validated_priority(input.priority, existing.priority, &mut errors);
    let tags = validated_tags(input.tags.clone(), existing.tags.clone(), &mut errors);
    let fields = match &input.fields {
        Some(raw) => {
            let parsed = parse_fields(raw, &mut errors);
            resolve_secret_fields(parsed, Some(&existing.fields), &mut errors)
        }
        None => existing.fields.clone(),
    };

    if !errors.is_empty() {
        return Err(ServiceError::Validation(errors));
    }

    Ok(ResolvedIndexer {
        name,
        implementation,
        config_contract,
        enable_rss: input.enable_rss.unwrap_or(existing.enable_rss),
        enable_automatic_search: input
            .enable_automatic_search
            .unwrap_or(existing.enable_automatic_search),
        enable_interactive_search: input
            .enable_interactive_search
            .unwrap_or(existing.enable_interactive_search),
        priority,
        download_client_id: input
            .download_client_id
            .unwrap_or(existing.download_client_id),
        tags,
        fields,
    })
}

fn validated_name(
    raw: Option<&str>,
    fallback: Option<&str>,
    errors: &mut Vec<ValidationError>,
) -> String {
    match raw {
        Some(value) => {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                errors.push(ValidationError::new("name", "Name is required"));
                fallback.unwrap_or_default().to_string()
            } else if trimmed.chars().count() > 200 {
                errors.push(ValidationError::new(
                    "name",
                    "Name must be 200 characters or fewer",
                ));
                fallback.unwrap_or(trimmed).to_string()
            } else {
                trimmed.to_string()
            }
        }
        None => match fallback {
            Some(value) => value.to_string(),
            None => {
                errors.push(ValidationError::new("name", "Name is required"));
                String::new()
            }
        },
    }
}

fn validated_implementation(
    raw: Option<&str>,
    fallback: Option<&str>,
    errors: &mut Vec<ValidationError>,
) -> String {
    match raw {
        Some(value) => {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                errors.push(ValidationError::new(
                    "implementation",
                    "Implementation is required",
                ));
                fallback.unwrap_or_default().to_string()
            } else if trimmed.chars().count() > 100 {
                errors.push(ValidationError::new(
                    "implementation",
                    "Implementation must be 100 characters or fewer",
                ));
                fallback.unwrap_or(trimmed).to_string()
            } else {
                canonicalize_implementation(trimmed)
            }
        }
        None => match fallback {
            Some(value) => value.to_string(),
            None => {
                errors.push(ValidationError::new(
                    "implementation",
                    "Implementation is required",
                ));
                String::new()
            }
        },
    }
}

fn canonicalize_implementation(value: &str) -> String {
    if value.eq_ignore_ascii_case("newznab") {
        "Newznab".to_string()
    } else if value.eq_ignore_ascii_case("torznab") {
        "Torznab".to_string()
    } else {
        value.to_string()
    }
}

fn validated_config_contract(
    raw: Option<&str>,
    implementation: &str,
    fallback: Option<&str>,
    errors: &mut Vec<ValidationError>,
) -> String {
    match raw {
        Some(value) => {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                errors.push(ValidationError::new(
                    "configContract",
                    "Config contract is required",
                ));
                fallback
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("{implementation}Settings"))
            } else if trimmed.chars().count() > 100 {
                errors.push(ValidationError::new(
                    "configContract",
                    "Config contract must be 100 characters or fewer",
                ));
                fallback
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("{implementation}Settings"))
            } else {
                trimmed.to_string()
            }
        }
        None => match fallback {
            Some(value) => value.to_string(),
            None => {
                let generated = format!("{implementation}Settings");
                if generated.chars().count() > 100 {
                    errors.push(ValidationError::new(
                        "configContract",
                        "Config contract must be 100 characters or fewer",
                    ));
                }
                generated
            }
        },
    }
}

fn validated_priority(raw: Option<i64>, fallback: i64, errors: &mut Vec<ValidationError>) -> i64 {
    match raw {
        Some(priority) => {
            if (1..=50).contains(&priority) {
                priority
            } else {
                errors.push(ValidationError::new(
                    "priority",
                    "Priority must be between 1 and 50",
                ));
                fallback
            }
        }
        None => fallback,
    }
}

fn validated_tags(
    raw: Option<Vec<i64>>,
    fallback: Vec<i64>,
    errors: &mut Vec<ValidationError>,
) -> Vec<i64> {
    match raw {
        Some(mut tags) => {
            if tags.iter().any(|tag| *tag < 0) {
                errors.push(ValidationError::new("tags", "Tags must be non-negative"));
            }
            tags.sort_unstable();
            tags.dedup();
            tags
        }
        None => fallback,
    }
}

fn parse_fields(raw: &Value, errors: &mut Vec<ValidationError>) -> Vec<(usize, IndexerField)> {
    let items = match raw {
        Value::Null => return Vec::new(),
        Value::Array(items) => items,
        _ => {
            errors.push(ValidationError::new(
                "fields",
                "Fields must be an array of objects",
            ));
            return Vec::new();
        }
    };

    if items.len() > 200 {
        errors.push(ValidationError::new(
            "fields",
            "Fields must contain at most 200 entries",
        ));
    }

    let mut seen = HashSet::new();
    let mut fields = Vec::new();

    for (index, item) in items.iter().enumerate() {
        let Some(object) = item.as_object() else {
            errors.push(ValidationError::new(
                format!("fields[{index}]"),
                "Field must be an object",
            ));
            continue;
        };

        let name = match object.get("name").and_then(Value::as_str) {
            Some(name) if !name.trim().is_empty() => name,
            Some(_) => {
                errors.push(ValidationError::new(
                    format!("fields[{index}].name"),
                    "Field name is required",
                ));
                continue;
            }
            None => {
                errors.push(ValidationError::new(
                    format!("fields[{index}].name"),
                    "Field name must be a string",
                ));
                continue;
            }
        };

        if name.chars().count() > 100 {
            errors.push(ValidationError::new(
                format!("fields[{index}].name"),
                "Field name must be 100 characters or fewer",
            ));
            continue;
        }

        if !seen.insert(name.to_ascii_lowercase()) {
            errors.push(ValidationError::new(
                format!("fields[{index}].name"),
                format!("Duplicate field name '{name}'"),
            ));
            continue;
        }

        let order = match object.get("order") {
            None | Some(Value::Null) => index as i64,
            Some(value) => match value.as_i64() {
                Some(order) => order,
                None => {
                    errors.push(ValidationError::new(
                        format!("fields[{index}].order"),
                        "Field order must be an integer",
                    ));
                    continue;
                }
            },
        };

        let value = object.get("value").cloned().unwrap_or(Value::Null);
        fields.push((
            index,
            IndexerField {
                order,
                name: name.to_string(),
                value,
            },
        ));
    }

    fields
}

fn resolve_secret_fields(
    fields: Vec<(usize, IndexerField)>,
    existing: Option<&[IndexerField]>,
    errors: &mut Vec<ValidationError>,
) -> Vec<IndexerField> {
    let mut resolved = Vec::with_capacity(fields.len());

    for (index, mut field) in fields {
        if is_secret_field(&field.name) && field.value.as_str() == Some(MASKED_SECRET) {
            let existing_value = existing.and_then(|fields| {
                find_matching_field(fields, &field.name).map(|candidate| candidate.value.clone())
            });

            match existing_value {
                Some(value) if has_non_empty_value(&value) => {
                    field.value = value;
                }
                _ => {
                    errors.push(ValidationError::new(
                        format!("fields[{index}].value"),
                        format!("Field '{}' requires a value", field.name),
                    ));
                }
            }
        }

        resolved.push(field);
    }

    resolved
}

fn to_resource(indexer: &Indexer) -> IndexerResource {
    let protocol = protocol_for(&indexer.implementation, &indexer.config_contract).to_string();

    IndexerResource {
        id: indexer.id,
        name: indexer.name.clone(),
        fields: mask_fields(&indexer.fields),
        implementation_name: indexer.implementation.clone(),
        implementation: indexer.implementation.clone(),
        config_contract: indexer.config_contract.clone(),
        info_link: String::new(),
        tags: indexer.tags.clone(),
        presets: Vec::new(),
        enable_rss: indexer.enable_rss,
        enable_automatic_search: indexer.enable_automatic_search,
        enable_interactive_search: indexer.enable_interactive_search,
        supports_rss: true,
        supports_search: true,
        protocol,
        priority: indexer.priority,
        download_client_id: indexer.download_client_id,
        added: indexer.added.clone(),
    }
}

fn schema_template(implementation: &str, protocol: &str) -> IndexerResource {
    IndexerResource {
        id: 0,
        name: implementation.to_string(),
        fields: vec![
            IndexerField {
                order: 0,
                name: "baseUrl".to_string(),
                value: Value::String(String::new()),
            },
            IndexerField {
                order: 1,
                name: "apiPath".to_string(),
                value: Value::String("/api".to_string()),
            },
            IndexerField {
                order: 2,
                name: "apiKey".to_string(),
                value: Value::String(String::new()),
            },
            IndexerField {
                order: 3,
                name: "categories".to_string(),
                value: Value::Array(Vec::new()),
            },
        ],
        implementation_name: implementation.to_string(),
        implementation: implementation.to_string(),
        config_contract: format!("{implementation}Settings"),
        info_link: String::new(),
        tags: Vec::new(),
        presets: Vec::new(),
        enable_rss: true,
        enable_automatic_search: true,
        enable_interactive_search: true,
        supports_rss: true,
        supports_search: true,
        protocol: protocol.to_string(),
        priority: 25,
        download_client_id: 0,
        added: String::new(),
    }
}

fn normalized_field_name(name: &str) -> String {
    name.to_ascii_lowercase().replace(['_', '-'], "")
}

fn find_matching_field<'a>(fields: &'a [IndexerField], name: &str) -> Option<&'a IndexerField> {
    if let Some(field) = fields
        .iter()
        .find(|field| field.name.eq_ignore_ascii_case(name))
    {
        return Some(field);
    }

    let normalized = normalized_field_name(name);
    let mut matches = fields
        .iter()
        .filter(|field| normalized_field_name(&field.name) == normalized);
    let candidate = matches.next()?;
    if matches.next().is_some() {
        return None;
    }
    Some(candidate)
}

pub(crate) fn is_secret_field(name: &str) -> bool {
    let lower = normalized_field_name(name);
    lower.contains("apikey")
        || lower.contains("password")
        || lower.contains("token")
        || lower.contains("secret")
}

fn has_non_empty_value(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::String(text) => !text.is_empty(),
        _ => true,
    }
}

fn mask_fields(fields: &[IndexerField]) -> Vec<IndexerField> {
    fields
        .iter()
        .map(|field| {
            let mut masked = field.clone();
            if is_secret_field(&masked.name) && has_non_empty_value(&masked.value) {
                masked.value = Value::String(MASKED_SECRET.to_string());
            }
            masked
        })
        .collect()
}

fn protocol_for(implementation: &str, config_contract: &str) -> &'static str {
    let implementation = implementation.to_ascii_lowercase();
    if implementation == "torznab" {
        "torrent"
    } else if implementation == "newznab" {
        "usenet"
    } else if config_contract.to_ascii_lowercase().contains("torznab") {
        "torrent"
    } else {
        "usenet"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_fields_are_detected_case_insensitively() {
        assert!(is_secret_field("apiKey"));
        assert!(is_secret_field("api_key"));
        assert!(is_secret_field("api-key"));
        assert!(is_secret_field("X-API-Key"));
        assert!(is_secret_field("password"));
        assert!(is_secret_field("indexerToken"));
        assert!(is_secret_field("clientSecret"));
        assert!(!is_secret_field("baseUrl"));
        assert!(!is_secret_field("categories"));
    }

    #[test]
    fn masking_keeps_empty_secrets_empty() {
        let fields = vec![
            IndexerField {
                order: 0,
                name: "apiKey".to_string(),
                value: Value::String("secret".to_string()),
            },
            IndexerField {
                order: 1,
                name: "password".to_string(),
                value: Value::String(String::new()),
            },
            IndexerField {
                order: 2,
                name: "categories".to_string(),
                value: serde_json::json!([2000]),
            },
        ];

        let masked = mask_fields(&fields);
        assert_eq!(masked[0].value, Value::String(MASKED_SECRET.to_string()));
        assert_eq!(masked[1].value, Value::String(String::new()));
        assert_eq!(masked[2].value, serde_json::json!([2000]));

        let non_string = vec![
            IndexerField {
                order: 0,
                name: "api_key".to_string(),
                value: serde_json::json!(12345),
            },
            IndexerField {
                order: 1,
                name: "api-key".to_string(),
                value: serde_json::json!({"nested": true}),
            },
            IndexerField {
                order: 2,
                name: "token".to_string(),
                value: Value::Null,
            },
        ];
        let masked = mask_fields(&non_string);
        assert_eq!(masked[0].value, Value::String(MASKED_SECRET.to_string()));
        assert_eq!(masked[1].value, Value::String(MASKED_SECRET.to_string()));
        assert_eq!(masked[2].value, Value::Null);
    }

    #[test]
    fn secret_placeholder_error_uses_request_field_index() {
        let raw = serde_json::json!([
            {"name": "", "value": "bad"},
            {"name": "apiKey", "value": MASKED_SECRET}
        ]);
        let mut errors = Vec::new();
        let parsed = parse_fields(&raw, &mut errors);
        let resolved = resolve_secret_fields(parsed, None, &mut errors);
        assert_eq!(resolved.len(), 1);
        assert!(
            errors
                .iter()
                .any(|error| error.property_name == "fields[1].value")
        );
    }

    #[test]
    fn protocol_derivation_follows_implementation_and_contract() {
        assert_eq!(protocol_for("Torznab", "TorznabSettings"), "torrent");
        assert_eq!(protocol_for("Newznab", "NewznabSettings"), "usenet");
        assert_eq!(protocol_for("Custom", "TorznabSettings"), "torrent");
        assert_eq!(protocol_for("Custom", "CustomSettings"), "usenet");
    }

    #[test]
    fn masked_placeholder_restores_non_string_secret_with_normalized_name() {
        let mut errors = Vec::new();
        let parsed = parse_fields(
            &serde_json::json!([{"name": "apiKey", "value": MASKED_SECRET}]),
            &mut errors,
        );
        let existing = vec![IndexerField {
            order: 0,
            name: "api_key".to_string(),
            value: serde_json::json!(12345),
        }];

        let resolved = resolve_secret_fields(parsed, Some(&existing), &mut errors);
        assert!(errors.is_empty());
        assert_eq!(resolved[0].value, serde_json::json!(12345));
    }

    #[test]
    fn ambiguous_normalized_secret_alias_is_rejected() {
        let mut errors = Vec::new();
        let parsed = parse_fields(
            &serde_json::json!([{"name": "apiKey", "value": MASKED_SECRET}]),
            &mut errors,
        );
        let existing = vec![
            IndexerField {
                order: 0,
                name: "api_key".to_string(),
                value: serde_json::json!("first"),
            },
            IndexerField {
                order: 1,
                name: "api-key".to_string(),
                value: serde_json::json!("second"),
            },
        ];

        let resolved = resolve_secret_fields(parsed, Some(&existing), &mut errors);
        assert_eq!(resolved[0].value.as_str(), Some(MASKED_SECRET));
        assert!(
            errors
                .iter()
                .any(|error| error.property_name == "fields[0].value")
        );
    }

    struct RacingRepository {
        inner: Arc<dyn IndexerRepository>,
        raced: std::sync::atomic::AtomicBool,
    }

    #[async_trait::async_trait]
    impl IndexerRepository for RacingRepository {
        async fn list(&self) -> Result<Vec<Indexer>, RepositoryError> {
            self.inner.list().await
        }

        async fn get(&self, id: i64) -> Result<Option<Indexer>, RepositoryError> {
            let snapshot = self.inner.get(id).await?;
            if !self.raced.swap(true, std::sync::atomic::Ordering::SeqCst)
                && let Some(existing) = snapshot.as_ref()
            {
                let mut fields = existing.fields.clone();
                for field in &mut fields {
                    if field.name.eq_ignore_ascii_case("apiKey") {
                        field.value = Value::String("new-key".to_string());
                    }
                }
                let expected_fields = serde_json::to_string(&existing.fields)
                    .map_err(|error| RepositoryError::Internal(error.into()))?;
                let changes = IndexerChanges {
                    name: existing.name.clone(),
                    implementation: existing.implementation.clone(),
                    config_contract: existing.config_contract.clone(),
                    enable_rss: existing.enable_rss,
                    enable_automatic_search: existing.enable_automatic_search,
                    enable_interactive_search: existing.enable_interactive_search,
                    priority: existing.priority,
                    download_client_id: existing.download_client_id,
                    tags: existing.tags.clone(),
                    fields,
                    updated_at: now_rfc3339(),
                };
                self.inner
                    .update(id, changes, expected_fields, existing.updated_at.clone())
                    .await?;
            }
            Ok(snapshot)
        }

        async fn find_by_name(&self, name: &str) -> Result<Option<Indexer>, RepositoryError> {
            self.inner.find_by_name(name).await
        }

        async fn create(&self, indexer: NewIndexer) -> Result<Indexer, RepositoryError> {
            self.inner.create(indexer).await
        }

        async fn update(
            &self,
            id: i64,
            changes: IndexerChanges,
            expected_fields: String,
            expected_updated_at: String,
        ) -> Result<Option<Indexer>, RepositoryError> {
            self.inner
                .update(id, changes, expected_fields, expected_updated_at)
                .await
        }

        async fn delete(&self, id: i64) -> Result<bool, RepositoryError> {
            self.inner.delete(id).await
        }
    }

    #[tokio::test]
    async fn masked_update_retries_when_secret_changes_concurrently() {
        let pool = crate::db::connect_memory().await.unwrap();
        let inner: Arc<dyn IndexerRepository> = Arc::new(
            crate::repositories::sqlite::SqliteIndexerRepository::new(pool),
        );
        let racing: Arc<dyn IndexerRepository> = Arc::new(RacingRepository {
            inner: inner.clone(),
            raced: std::sync::atomic::AtomicBool::new(false),
        });
        let service = IndexerService::new(racing);
        let created = service
            .create(IndexerInput {
                name: Some("Racing Indexer".to_string()),
                implementation: Some("Newznab".to_string()),
                fields: Some(serde_json::json!([
                    {"name": "baseUrl", "value": "http://example.invalid"},
                    {"name": "apiKey", "value": "old-key"}
                ])),
                ..Default::default()
            })
            .await
            .unwrap();
        let updated = service
            .update(
                created.id,
                IndexerInput {
                    fields: Some(serde_json::json!([
                        {"name": "baseUrl", "value": "http://example.invalid"},
                        {"name": "apiKey", "value": MASKED_SECRET}
                    ])),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        let key = updated
            .fields
            .iter()
            .find(|field| field.name == "apiKey")
            .unwrap()
            .value
            .clone();
        assert_eq!(key, Value::String(MASKED_SECRET.to_string()));
        let stored = inner.get(created.id).await.unwrap().unwrap();
        let stored_key = stored
            .fields
            .iter()
            .find(|field| field.name == "apiKey")
            .unwrap()
            .value
            .clone();
        assert_eq!(stored_key, Value::String("new-key".to_string()));
    }
}
