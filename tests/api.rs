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
