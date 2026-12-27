use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use readarr_rs::bootstrap;
use readarr_rs::build_app;
use readarr_rs::db;
use readarr_rs::metadata::UnconfiguredMetadataProvider;
use serde_json::{Value, json};
use tower::ServiceExt;

const API_KEY: &str = "test-api-key";

fn authed(builder: axum::http::request::Builder) -> axum::http::request::Builder {
    builder.header("x-api-key", API_KEY)
}

async fn test_app() -> axum::Router {
    let pool = db::connect_memory().await.expect("in-memory database");

    build_app(bootstrap::sqlite_state(
        pool,
        Arc::new(UnconfiguredMetadataProvider),
        Some(API_KEY.to_string()),
        false,
    ))
}

async fn response_json(response: axum::response::Response) -> Value {
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("response body")
        .to_bytes();

    serde_json::from_slice(&bytes).expect("json response")
}

async fn send(
    app: &axum::Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> axum::response::Response {
    let builder = authed(Request::builder().method(method).uri(uri));

    match body {
        Some(body) => app
            .clone()
            .oneshot(
                builder
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap(),
        None => app
            .clone()
            .oneshot(builder.body(Body::empty()).unwrap())
            .await
            .unwrap(),
    }
}

fn resource_field<'a>(resource: &'a Value, name: &str) -> &'a Value {
    resource["fields"]
        .as_array()
        .expect("fields array")
        .iter()
        .find(|field| field["name"] == name)
        .unwrap_or_else(|| panic!("missing field {name}"))
}

fn validation_properties(body: &Value) -> Vec<String> {
    body.as_array()
        .expect("validation error array")
        .iter()
        .map(|error| {
            error["propertyName"]
                .as_str()
                .expect("propertyName")
                .to_string()
        })
        .collect()
}

fn prowlarr_newznab_payload(name: &str, api_key: &str) -> Value {
    json!({
        "id": 0,
        "name": name,
        "implementation": "Newznab",
        "implementationName": "Newznab",
        "configContract": "NewznabSettings",
        "enableRss": true,
        "enableAutomaticSearch": true,
        "enableInteractiveSearch": true,
        "priority": 25,
        "downloadClientId": 0,
        "tags": [2, 1, 2],
        "fields": [
            {"order": 0, "name": "baseUrl", "value": "http://prowlarr:9696/1/"},
            {"order": 1, "name": "apiPath", "value": "/api"},
            {"order": 2, "name": "apiKey", "value": api_key},
            {"order": 3, "name": "categories", "value": [2000, 5000]}
        ]
    })
}

#[tokio::test]
async fn system_status_is_available() {
    let app = test_app().await;
    let response = app
        .oneshot(
            authed(Request::builder())
                .uri("/api/v1/system/status")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response_json(response).await;
    assert_eq!(body["appName"], "readarr-rs");
    assert_eq!(body["database"], "sqlite");
}

#[tokio::test]
async fn author_and_book_crud() {
    let app = test_app().await;

    let author_response = app
        .clone()
        .oneshot(
            authed(Request::post("/api/v1/author"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"name":"Frank Herbert"}"#))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(author_response.status(), StatusCode::CREATED);

    let author = response_json(author_response).await;
    assert_eq!(author["name"], "Frank Herbert");
    assert_eq!(author["sortName"], "Herbert, Frank");
    let author_id = author["id"].as_i64().unwrap();

    let book_response = app
        .clone()
        .oneshot(
            authed(Request::post("/api/v1/book"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(format!(
                    r#"{{"authorId":{author_id},"title":"Dune","releaseDate":"1965-08-01"}}"#
                )))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(book_response.status(), StatusCode::CREATED);

    let book = response_json(book_response).await;
    assert_eq!(book["title"], "Dune");
    let book_id = book["id"].as_i64().unwrap();

    let detail_response = app
        .clone()
        .oneshot(
            authed(Request::builder())
                .uri(format!("/api/v1/book/{book_id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(detail_response.status(), StatusCode::OK);
    let detail = response_json(detail_response).await;
    assert_eq!(detail["book"]["title"], "Dune");
    assert_eq!(detail["editions"].as_array().unwrap().len(), 0);

    let list_response = app
        .clone()
        .oneshot(
            authed(Request::builder())
                .uri(format!("/api/v1/book?authorId={author_id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(list_response.status(), StatusCode::OK);
    assert_eq!(
        response_json(list_response).await.as_array().unwrap().len(),
        1
    );
}

#[tokio::test]
async fn edition_can_be_added_to_a_book() {
    let app = test_app().await;

    let author = response_json(
        app.clone()
            .oneshot(
                authed(Request::post("/api/v1/author"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"name":"Ursula K. Le Guin"}"#))
                    .unwrap(),
            )
            .await
            .unwrap(),
    )
    .await;

    let book = response_json(
        app.clone()
            .oneshot(
                authed(Request::post("/api/v1/book"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(format!(
                        r#"{{"authorId":{},"title":"The Dispossessed"}}"#,
                        author["id"]
                    )))
                    .unwrap(),
            )
            .await
            .unwrap(),
    )
    .await;

    let response = app
        .clone()
        .oneshot(
            authed(Request::post(format!(
                "/api/v1/book/{}/edition",
                book["id"]
            )))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                r#"{"format":"epub","language":"eng","monitored":true}"#,
            ))
            .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);
    let edition = response_json(response).await;
    assert_eq!(edition["format"], "epub");
    assert_eq!(edition["monitored"], true);
}

#[tokio::test]
async fn metadata_endpoint_reports_not_configured() {
    let app = test_app().await;
    let response = app
        .oneshot(
            authed(Request::builder())
                .uri("/api/v1/metadata/search?q=dune")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED);
    let body = response_json(response).await;
    assert_eq!(body["error"], "not_implemented");
}

#[tokio::test]
async fn queue_is_empty() {
    let app = test_app().await;
    let response = app
        .oneshot(
            authed(Request::builder())
                .uri("/api/v1/queue")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response_json(response).await.as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn metadata_status_reports_openlibrary() {
    let pool = db::connect_memory().await.expect("in-memory database");
    let provider =
        readarr_rs::metadata::openlibrary::OpenLibraryProvider::new("http://127.0.0.1:9")
            .expect("provider");

    let app = build_app(bootstrap::sqlite_state(
        pool,
        Arc::new(provider),
        Some(API_KEY.to_string()),
        false,
    ));

    let response = app
        .oneshot(
            authed(Request::builder())
                .uri("/api/v1/metadata/status")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["configured"], true);
    assert_eq!(body["provider"], "openlibrary");
    assert_eq!(body["planned"], false);
}

#[tokio::test]
async fn auth_setup_login_and_protected_routes() {
    let app = test_app().await;

    let status_response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/status")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(status_response.status(), StatusCode::OK);
    let status = response_json(status_response).await;
    assert_eq!(status["setupRequired"], true);

    let unauthorized = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/author")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(unauthorized.status(), StatusCode::UNAUTHORIZED);

    let setup_response = app
        .clone()
        .oneshot(
            Request::post("/api/v1/auth/setup")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"username":"admin","password":"correct horse"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(setup_response.status(), StatusCode::CREATED);
    let cookie = setup_response
        .headers()
        .get(header::SET_COOKIE)
        .expect("session cookie")
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();
    let setup = response_json(setup_response).await;
    assert_eq!(setup["username"], "admin");

    let me_response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/me")
                .header(header::COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(me_response.status(), StatusCode::OK);
    assert_eq!(response_json(me_response).await["username"], "admin");

    let author_response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/author")
                .header(header::COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(author_response.status(), StatusCode::OK);

    let repeat_setup = app
        .clone()
        .oneshot(
            Request::post("/api/v1/auth/setup")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"username":"other","password":"correct horse"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(repeat_setup.status(), StatusCode::CONFLICT);

    let wrong_login = app
        .clone()
        .oneshot(
            Request::post("/api/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"username":"admin","password":"wrong"}"#))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(wrong_login.status(), StatusCode::UNAUTHORIZED);

    let login_response = app
        .clone()
        .oneshot(
            Request::post("/api/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"username":"admin","password":"correct horse"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(login_response.status(), StatusCode::OK);

    let logout_response = app
        .clone()
        .oneshot(
            Request::post("/api/v1/auth/logout")
                .header(header::COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(logout_response.status(), StatusCode::NO_CONTENT);

    let after_logout = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/me")
                .header(header::COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(after_logout.status(), StatusCode::UNAUTHORIZED);

    let api_key_response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/author")
                .header("x-api-key", API_KEY)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(api_key_response.status(), StatusCode::OK);
}

#[tokio::test]
async fn indexer_crud_lifecycle_and_masking() {
    let app = test_app().await;

    let create_response = send(
        &app,
        "POST",
        "/api/v1/indexer?forceSave=true",
        Some(prowlarr_newznab_payload(
            "NZB A (Prowlarr)",
            "super-secret-key",
        )),
    )
    .await;

    assert_eq!(create_response.status(), StatusCode::CREATED);
    let location = create_response
        .headers()
        .get(header::LOCATION)
        .expect("location header")
        .to_str()
        .unwrap()
        .to_string();
    let created = response_json(create_response).await;
    let indexer_id = created["id"].as_i64().unwrap();
    assert_eq!(location, format!("/api/v1/indexer/{indexer_id}"));

    assert_eq!(created["name"], "NZB A (Prowlarr)");
    assert_eq!(created["implementationName"], "Newznab");
    assert_eq!(created["implementation"], "Newznab");
    assert_eq!(created["configContract"], "NewznabSettings");
    assert_eq!(created["infoLink"], "");
    assert_eq!(created["tags"], json!([1, 2]));
    assert_eq!(created["presets"], json!([]));
    assert_eq!(created["enableRss"], true);
    assert_eq!(created["enableAutomaticSearch"], true);
    assert_eq!(created["enableInteractiveSearch"], true);
    assert_eq!(created["supportsRss"], true);
    assert_eq!(created["supportsSearch"], true);
    assert_eq!(created["protocol"], "usenet");
    assert_eq!(created["priority"], 25);
    assert_eq!(created["downloadClientId"], 0);
    assert!(created["added"].as_str().unwrap().ends_with('Z'));
    assert_eq!(
        resource_field(&created, "baseUrl")["value"],
        "http://prowlarr:9696/1/"
    );
    assert_eq!(resource_field(&created, "apiPath")["value"], "/api");
    assert_eq!(resource_field(&created, "apiKey")["value"], "********");
    assert_eq!(
        resource_field(&created, "categories")["value"],
        json!([2000, 5000])
    );
    assert!(!created.to_string().contains("super-secret-key"));

    let get_response = send(&app, "GET", &format!("/api/v1/indexer/{indexer_id}"), None).await;
    assert_eq!(get_response.status(), StatusCode::OK);
    let fetched = response_json(get_response).await;
    assert_eq!(fetched["name"], "NZB A (Prowlarr)");
    assert_eq!(resource_field(&fetched, "apiKey")["value"], "********");

    let list_response = send(&app, "GET", "/api/v1/indexer", None).await;
    assert_eq!(list_response.status(), StatusCode::OK);
    let list = response_json(list_response).await;
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert_eq!(list[0]["id"], indexer_id);

    let update_response = send(
        &app,
        "PUT",
        &format!("/api/v1/indexer/{indexer_id}?forceSave=true"),
        Some(json!({
            "id": 999999,
            "name": "NZB A Updated",
            "priority": 40,
            "tags": [3],
            "fields": [
                {"order": 0, "name": "baseUrl", "value": "http://prowlarr:9696/2/"},
                {"order": 1, "name": "apiPath", "value": "/api"},
                {"order": 2, "name": "apiKey", "value": "********"},
                {"order": 3, "name": "categories", "value": [7000]}
            ]
        })),
    )
    .await;

    assert_eq!(update_response.status(), StatusCode::ACCEPTED);
    let update_location = update_response
        .headers()
        .get(header::LOCATION)
        .expect("location header")
        .to_str()
        .unwrap()
        .to_string();
    assert_eq!(update_location, format!("/api/v1/indexer/{indexer_id}"));
    let updated = response_json(update_response).await;
    assert_eq!(updated["id"], indexer_id);
    assert_eq!(updated["name"], "NZB A Updated");
    assert_eq!(updated["priority"], 40);
    assert_eq!(updated["tags"], json!([3]));
    assert_eq!(
        resource_field(&updated, "baseUrl")["value"],
        "http://prowlarr:9696/2/"
    );
    assert_eq!(resource_field(&updated, "apiKey")["value"], "********");
    assert_eq!(
        resource_field(&updated, "categories")["value"],
        json!([7000])
    );

    let missing_body_id = send(&app, "GET", "/api/v1/indexer/999999", None).await;
    assert_eq!(missing_body_id.status(), StatusCode::NOT_FOUND);

    let partial_update = send(
        &app,
        "PUT",
        &format!("/api/v1/indexer/{indexer_id}"),
        Some(json!({"priority": 10})),
    )
    .await;
    assert_eq!(partial_update.status(), StatusCode::ACCEPTED);
    let partially_updated = response_json(partial_update).await;
    assert_eq!(partially_updated["priority"], 10);
    assert_eq!(partially_updated["name"], "NZB A Updated");
    assert_eq!(partially_updated["tags"], json!([3]));
    assert_eq!(
        resource_field(&partially_updated, "categories")["value"],
        json!([7000])
    );

    let delete_response = send(
        &app,
        "DELETE",
        &format!("/api/v1/indexer/{indexer_id}"),
        None,
    )
    .await;
    assert_eq!(delete_response.status(), StatusCode::OK);
    assert_eq!(response_json(delete_response).await, json!({}));

    let get_deleted = send(&app, "GET", &format!("/api/v1/indexer/{indexer_id}"), None).await;
    assert_eq!(get_deleted.status(), StatusCode::NOT_FOUND);
    let get_deleted_body = response_json(get_deleted).await;
    assert!(get_deleted_body["message"].as_str().is_some());

    let delete_missing = send(
        &app,
        "DELETE",
        &format!("/api/v1/indexer/{indexer_id}"),
        None,
    )
    .await;
    assert_eq!(delete_missing.status(), StatusCode::NOT_FOUND);

    let update_missing = send(
        &app,
        "PUT",
        "/api/v1/indexer/999999",
        Some(json!({"priority": 20})),
    )
    .await;
    assert_eq!(update_missing.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn indexer_rejects_generated_config_contract_over_limit() {
    let app = test_app().await;
    let implementation = "a".repeat(100);
    let payload = json!({
        "name": "Long Implementation",
        "implementation": implementation,
        "fields": [{"name": "baseUrl", "value": "http://example.invalid"}]
    });
    let create = send(&app, "POST", "/api/v1/indexer", Some(payload.clone())).await;
    assert_eq!(create.status(), StatusCode::BAD_REQUEST);
    let errors = response_json(create).await;
    assert!(errors.as_array().unwrap().iter().any(|error| {
        error["propertyName"] == "configContract"
            && error["errorMessage"] == "Config contract must be 100 characters or fewer"
    }));

    let probe = send(&app, "POST", "/api/v1/indexer/test", Some(payload.clone())).await;
    assert_eq!(probe.status(), StatusCode::BAD_REQUEST);

    let mut explicit = payload;
    explicit["configContract"] = json!("CustomSettings");
    let created = send(&app, "POST", "/api/v1/indexer", Some(explicit)).await;
    assert_eq!(created.status(), StatusCode::CREATED);
    let created = response_json(created).await;
    assert_eq!(created["configContract"], "CustomSettings");
}

#[tokio::test]
async fn indexer_list_is_sorted_case_insensitively() {
    let app = test_app().await;

    for name in ["zeta", "Alpha", "beta"] {
        let response = send(
            &app,
            "POST",
            "/api/v1/indexer",
            Some(prowlarr_newznab_payload(name, "key")),
        )
        .await;
        assert_eq!(response.status(), StatusCode::CREATED);
    }

    let list_response = send(&app, "GET", "/api/v1/indexer", None).await;
    assert_eq!(list_response.status(), StatusCode::OK);
    let list = response_json(list_response).await;
    let names: Vec<&str> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|indexer| indexer["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["Alpha", "beta", "zeta"]);
}

#[tokio::test]
async fn indexer_masked_secret_is_preserved_in_storage_across_update() {
    let pool = db::connect_memory().await.expect("in-memory database");
    let app = build_app(bootstrap::sqlite_state(
        pool.clone(),
        Arc::new(UnconfiguredMetadataProvider),
        Some(API_KEY.to_string()),
        false,
    ));

    let created = response_json(
        send(
            &app,
            "POST",
            "/api/v1/indexer",
            Some(prowlarr_newznab_payload("Secret Keeper", "original-key")),
        )
        .await,
    )
    .await;
    let indexer_id = created["id"].as_i64().unwrap();

    let updated_response = send(
        &app,
        "PUT",
        &format!("/api/v1/indexer/{indexer_id}"),
        Some(json!({
            "name": "Secret Keeper Updated",
            "priority": 30,
            "fields": [
                {"order": 0, "name": "baseUrl", "value": "http://prowlarr:9696/1/"},
                {"order": 1, "name": "apiPath", "value": "/api"},
                {"order": 2, "name": "apiKey", "value": "********"},
                {"order": 3, "name": "categories", "value": [9000]}
            ]
        })),
    )
    .await;
    assert_eq!(updated_response.status(), StatusCode::ACCEPTED);
    let updated = response_json(updated_response).await;
    assert_eq!(resource_field(&updated, "apiKey")["value"], "********");
    assert_eq!(
        resource_field(&updated, "categories")["value"],
        json!([9000])
    );

    let stored_fields: String = sqlx::query_scalar("SELECT fields FROM indexer WHERE id = ?")
        .bind(indexer_id)
        .fetch_one(&pool)
        .await
        .expect("stored fields");
    let stored: Value = serde_json::from_str(&stored_fields).expect("fields json");
    let api_key = stored
        .as_array()
        .unwrap()
        .iter()
        .find(|field| field["name"] == "apiKey")
        .unwrap()["value"]
        .clone();
    assert_eq!(api_key, "original-key");
}

#[tokio::test]
async fn indexer_create_rejects_masked_placeholder_secret() {
    let app = test_app().await;

    let response = send(
        &app,
        "POST",
        "/api/v1/indexer",
        Some(prowlarr_newznab_payload("Placeholder", "********")),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = response_json(response).await;
    assert!(
        body.as_array()
            .unwrap()
            .iter()
            .any(|error| error["errorMessage"] == "Field 'apiKey' requires a value")
    );
    assert!(!body.to_string().contains("********"));

    let list = response_json(send(&app, "GET", "/api/v1/indexer", None).await).await;
    assert_eq!(list.as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn indexer_duplicate_name_is_validation_error() {
    let app = test_app().await;

    let first = send(
        &app,
        "POST",
        "/api/v1/indexer",
        Some(prowlarr_newznab_payload("Dup Name", "key")),
    )
    .await;
    assert_eq!(first.status(), StatusCode::CREATED);
    let first_id = response_json(first).await["id"].as_i64().unwrap();

    let duplicate = send(
        &app,
        "POST",
        "/api/v1/indexer",
        Some(prowlarr_newznab_payload("dup name", "key")),
    )
    .await;
    assert_eq!(duplicate.status(), StatusCode::BAD_REQUEST);
    let duplicate_body = response_json(duplicate).await;
    assert!(validation_properties(&duplicate_body).contains(&"name".to_string()));

    let second = send(
        &app,
        "POST",
        "/api/v1/indexer",
        Some(prowlarr_newznab_payload("Other Name", "key")),
    )
    .await;
    assert_eq!(second.status(), StatusCode::CREATED);
    let second_id = response_json(second).await["id"].as_i64().unwrap();

    let duplicate_update = send(
        &app,
        "PUT",
        &format!("/api/v1/indexer/{second_id}"),
        Some(json!({"name": "DUP NAME"})),
    )
    .await;
    assert_eq!(duplicate_update.status(), StatusCode::BAD_REQUEST);
    let duplicate_update_body = response_json(duplicate_update).await;
    assert!(validation_properties(&duplicate_update_body).contains(&"name".to_string()));

    let same_name_update = send(
        &app,
        "PUT",
        &format!("/api/v1/indexer/{first_id}"),
        Some(json!({"name": "dup name"})),
    )
    .await;
    assert_eq!(same_name_update.status(), StatusCode::ACCEPTED);
}

#[tokio::test]
async fn indexer_validation_errors_cover_inputs() {
    let app = test_app().await;

    let response = send(
        &app,
        "POST",
        "/api/v1/indexer",
        Some(json!({
            "name": "  ",
            "implementation": "",
            "configContract": " ",
            "priority": 51,
            "tags": [-1, 3],
            "fields": [
                {"name": "baseUrl"},
                {"name": "BASEURL"},
                {"name": ""},
                "not-an-object",
                {"name": "ok", "order": "bad"}
            ]
        })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = response_json(response).await;
    let properties = validation_properties(&body);
    for expected in [
        "name",
        "implementation",
        "configContract",
        "priority",
        "tags",
        "fields[1].name",
        "fields[2].name",
        "fields[3]",
        "fields[4].order",
    ] {
        assert!(
            properties.contains(&expected.to_string()),
            "missing validation error for {expected}: {properties:?}"
        );
    }
    assert!(
        body.as_array()
            .unwrap()
            .iter()
            .all(|error| error["severity"] == "error")
    );

    let non_array_fields = send(
        &app,
        "POST",
        "/api/v1/indexer",
        Some(json!({
            "name": "Bad Fields",
            "implementation": "Newznab",
            "fields": "not-an-array"
        })),
    )
    .await;
    assert_eq!(non_array_fields.status(), StatusCode::BAD_REQUEST);
    let non_array_body = response_json(non_array_fields).await;
    assert!(validation_properties(&non_array_body).contains(&"fields".to_string()));
}

#[tokio::test]
async fn indexer_torznab_and_unknown_protocols() {
    let app = test_app().await;

    let torznab = send(
        &app,
        "POST",
        "/api/v1/indexer",
        Some(json!({
            "name": "Torrent A",
            "implementation": "torznab",
            "fields": [
                {"name": "baseUrl", "value": "http://prowlarr:9696/2/"},
                {"name": "apiKey", "value": "key"}
            ]
        })),
    )
    .await;
    assert_eq!(torznab.status(), StatusCode::CREATED);
    let torznab = response_json(torznab).await;
    assert_eq!(torznab["implementation"], "Torznab");
    assert_eq!(torznab["implementationName"], "Torznab");
    assert_eq!(torznab["configContract"], "TorznabSettings");
    assert_eq!(torznab["protocol"], "torrent");
    assert_eq!(resource_field(&torznab, "baseUrl")["order"], 0);
    assert_eq!(resource_field(&torznab, "apiKey")["order"], 1);

    let custom_torznab = send(
        &app,
        "POST",
        "/api/v1/indexer",
        Some(json!({
            "name": "Custom Torrent",
            "implementation": "Custom",
            "configContract": "TorznabSettings"
        })),
    )
    .await;
    assert_eq!(custom_torznab.status(), StatusCode::CREATED);
    let custom_torznab = response_json(custom_torznab).await;
    assert_eq!(custom_torznab["implementation"], "Custom");
    assert_eq!(custom_torznab["protocol"], "torrent");

    let custom_usenet = send(
        &app,
        "POST",
        "/api/v1/indexer",
        Some(json!({
            "name": "Custom Usenet",
            "implementation": "Custom"
        })),
    )
    .await;
    assert_eq!(custom_usenet.status(), StatusCode::CREATED);
    let custom_usenet = response_json(custom_usenet).await;
    assert_eq!(custom_usenet["configContract"], "CustomSettings");
    assert_eq!(custom_usenet["protocol"], "usenet");
}

#[tokio::test]
async fn indexer_schema_returns_default_templates() {
    let app = test_app().await;

    let response = send(&app, "GET", "/api/v1/indexer/schema", None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let schema = response_json(response).await;
    let templates = schema.as_array().expect("schema array");
    assert_eq!(templates.len(), 2);

    for (template, (name, protocol)) in templates
        .iter()
        .zip([("Newznab", "usenet"), ("Torznab", "torrent")])
    {
        assert_eq!(template["id"], 0);
        assert_eq!(template["name"], name);
        assert_eq!(template["implementation"], name);
        assert_eq!(template["implementationName"], name);
        assert_eq!(template["configContract"], format!("{name}Settings"));
        assert_eq!(template["protocol"], protocol);
        assert_eq!(template["infoLink"], "");
        assert_eq!(template["tags"], json!([]));
        assert_eq!(template["presets"], json!([]));
        assert_eq!(template["enableRss"], true);
        assert_eq!(template["enableAutomaticSearch"], true);
        assert_eq!(template["enableInteractiveSearch"], true);
        assert_eq!(template["supportsRss"], true);
        assert_eq!(template["supportsSearch"], true);
        assert_eq!(template["priority"], 25);
        assert_eq!(template["downloadClientId"], 0);

        let fields = template["fields"].as_array().expect("fields array");
        let summary: Vec<(i64, &str, Value)> = fields
            .iter()
            .map(|field| {
                (
                    field["order"].as_i64().unwrap(),
                    field["name"].as_str().unwrap(),
                    field["value"].clone(),
                )
            })
            .collect();
        assert_eq!(
            summary,
            vec![
                (0, "baseUrl", json!("")),
                (1, "apiPath", json!("/api")),
                (2, "apiKey", json!("")),
                (3, "categories", json!([])),
            ]
        );
    }
}

#[tokio::test]
async fn indexer_test_endpoint_validates_without_persisting() {
    let app = test_app().await;

    let tested = send(
        &app,
        "POST",
        "/api/v1/indexer/test",
        Some(prowlarr_newznab_payload("Test Indexer", "test-secret")),
    )
    .await;
    assert_eq!(tested.status(), StatusCode::OK);
    let tested = response_json(tested).await;
    assert_eq!(tested["id"], 0);
    assert_eq!(tested["name"], "Test Indexer");
    assert_eq!(tested["protocol"], "usenet");
    assert_eq!(resource_field(&tested, "apiKey")["value"], "********");
    assert!(!tested["added"].as_str().unwrap().is_empty());

    let list = response_json(send(&app, "GET", "/api/v1/indexer", None).await).await;
    assert_eq!(list.as_array().unwrap().len(), 0);

    let invalid = send(
        &app,
        "POST",
        "/api/v1/indexer/test",
        Some(json!({"name": "", "implementation": "Newznab"})),
    )
    .await;
    assert_eq!(invalid.status(), StatusCode::BAD_REQUEST);
    let invalid_body = response_json(invalid).await;
    assert!(validation_properties(&invalid_body).contains(&"name".to_string()));

    let created_response = send(
        &app,
        "POST",
        "/api/v1/indexer",
        Some(prowlarr_newznab_payload("Existing", "existing-secret")),
    )
    .await;
    assert_eq!(created_response.status(), StatusCode::CREATED);
    let created = response_json(created_response).await;
    let existing_id = created["id"].as_i64().unwrap();
    let existing_added = created["added"].as_str().unwrap().to_string();

    let tested_existing = send(
        &app,
        "POST",
        "/api/v1/indexer/test",
        Some(json!({
            "id": existing_id,
            "name": "Existing",
            "priority": 30,
            "fields": [
                {"order": 0, "name": "baseUrl", "value": "http://prowlarr:9696/1/"},
                {"order": 1, "name": "apiPath", "value": "/api"},
                {"order": 2, "name": "apiKey", "value": "********"},
                {"order": 3, "name": "categories", "value": [5000]}
            ]
        })),
    )
    .await;
    assert_eq!(tested_existing.status(), StatusCode::OK);
    let tested_existing = response_json(tested_existing).await;
    assert_eq!(tested_existing["id"], existing_id);
    assert_eq!(tested_existing["added"], existing_added);
    assert_eq!(tested_existing["priority"], 30);
    assert_eq!(
        resource_field(&tested_existing, "apiKey")["value"],
        "********"
    );
    assert_eq!(
        resource_field(&tested_existing, "categories")["value"],
        json!([5000])
    );

    let list = response_json(send(&app, "GET", "/api/v1/indexer", None).await).await;
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert_eq!(list[0]["priority"], 25);

    let placeholder_without_existing = send(
        &app,
        "POST",
        "/api/v1/indexer/test",
        Some(prowlarr_newznab_payload("New Placeholder", "********")),
    )
    .await;
    assert_eq!(
        placeholder_without_existing.status(),
        StatusCode::BAD_REQUEST
    );
}
