use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use readarr_rs::bootstrap;
use readarr_rs::build_app;
use readarr_rs::db;
use readarr_rs::metadata::UnconfiguredMetadataProvider;
use serde_json::Value;
use tower::ServiceExt;

async fn test_app() -> axum::Router {
    let pool = db::connect_memory().await.expect("in-memory database");

    build_app(bootstrap::sqlite_state(
        pool,
        Arc::new(UnconfiguredMetadataProvider),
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

#[tokio::test]
async fn system_status_is_available() {
    let app = test_app().await;
    let response = app
        .oneshot(
            Request::builder()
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
            Request::post("/api/v1/author")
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
            Request::post("/api/v1/book")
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
            Request::builder()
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
            Request::builder()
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
                Request::post("/api/v1/author")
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
                Request::post("/api/v1/book")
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
            Request::post(format!("/api/v1/book/{}/edition", book["id"]))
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
            Request::builder()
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
            Request::builder()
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

    let app = build_app(bootstrap::sqlite_state(pool, Arc::new(provider)));

    let response = app
        .oneshot(
            Request::builder()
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
