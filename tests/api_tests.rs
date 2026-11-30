// tests/api_tests.rs
// Integration tests for the task API

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use axum_api::{
    db::{pool::create_pool, tasks::TaskRepository},
    handlers::tasks::AppState,
    routes::tasks::task_routes,
};
use serde_json::{Value, json};
use tower::ServiceExt;

// Helper function to create test app backed by DATABASE_URL
async fn setup_test_app() -> Router {
    dotenvy::dotenv().ok();
    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set for integration tests");
    let pool = create_pool(&database_url)
        .await
        .expect("Failed to connect to test database");
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    let state = AppState {
        task_repo: TaskRepository::new(pool),
    };

    task_routes().with_state(state)
}

#[tokio::test]
#[ignore = "requires a running PostgreSQL instance and DATABASE_URL"]
async fn test_create_task() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/tasks")
                .header("Content-Type", "application/json")
                .body(Body::from(
                    json!({
                        "title": "Test Task",
                        "description": "A test task"
                    })
                    .to_string(),
                ))
                .expect("valid request"),
        )
        .await
        .expect("request should succeed");

    assert_eq!(response.status(), StatusCode::CREATED);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read body");
    let task: Value = serde_json::from_slice(&body).expect("valid JSON");
    assert_eq!(task["title"], "Test Task");
    assert_eq!(task["status"], "pending");
}

#[tokio::test]
#[ignore = "requires a running PostgreSQL instance and DATABASE_URL"]
async fn test_create_task_empty_title() {
    let app = setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/tasks")
                .header("Content-Type", "application/json")
                .body(Body::from(
                    json!({
                        "title": "",
                    })
                    .to_string(),
                ))
                .expect("valid request"),
        )
        .await
        .expect("request should succeed");

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}
