// src/routes/tasks.rs
// Route definitions for task endpoints and Swagger UI

use axum::{
    Router,
    routing::{delete, get, patch, post},
};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::error::ErrorResponse;
use crate::handlers::tasks::{
    AppState, create_task, delete_task, get_task, health, list_tasks, liveness, root, update_task,
};
use crate::models::task::{CreateTask, Task, TaskStatus, UpdateTask};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "axum-api",
        version = "0.1.0",
        description = "REST API for managing tasks, built with Axum, SQLx, and PostgreSQL."
    ),
    paths(
        crate::handlers::tasks::root,
        crate::handlers::tasks::liveness,
        crate::handlers::tasks::health,
        crate::handlers::tasks::list_tasks,
        crate::handlers::tasks::create_task,
        crate::handlers::tasks::get_task,
        crate::handlers::tasks::update_task,
        crate::handlers::tasks::delete_task,
    ),
    components(
        schemas(Task, TaskStatus, CreateTask, UpdateTask, ErrorResponse)
    ),
    tags(
        (name = "health", description = "Service metadata endpoints"),
        (name = "tasks", description = "Task management endpoints")
    )
)]
pub struct ApiDoc;

/// Build health probe routes (exempt from rate limiting in the production router).
pub fn health_routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .route("/health/live", get(liveness))
        .route("/health/ready", get(health))
}

/// Build the task API routes with optional Swagger UI.
pub fn api_routes(enable_swagger: bool) -> Router<AppState> {
    let router = Router::new()
        .route("/", get(root))
        // Collection routes
        .route("/tasks", get(list_tasks))
        .route("/tasks", post(create_task))
        // Individual resource routes
        .route("/tasks/{id}", get(get_task))
        .route("/tasks/{id}", patch(update_task))
        .route("/tasks/{id}", delete(delete_task));

    if enable_swagger {
        router.merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
    } else {
        router
    }
}

/// Build the task router with all endpoints and optional Swagger UI (controlled by `ENABLE_SWAGGER`).
pub fn task_routes() -> Router<AppState> {
    let enable_swagger = crate::config::parse_bool_env("ENABLE_SWAGGER", true);
    task_routes_with_swagger(enable_swagger)
}

/// Build the task router with an explicit Swagger UI toggle.
pub fn task_routes_with_swagger(enable_swagger: bool) -> Router<AppState> {
    health_routes().merge(api_routes(enable_swagger))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn openapi_spec_contains_task_paths_and_schemas() {
        let doc = ApiDoc::openapi();
        assert!(doc.paths.paths.contains_key("/"));
        assert!(doc.paths.paths.contains_key("/health"));
        assert!(doc.paths.paths.contains_key("/health/live"));
        assert!(doc.paths.paths.contains_key("/tasks"));
        assert!(doc.paths.paths.contains_key("/tasks/{id}"));

        let schemas = &doc.components.expect("components should exist").schemas;
        assert!(schemas.contains_key("Task"));
        assert!(schemas.contains_key("TaskStatus"));
        assert!(schemas.contains_key("CreateTask"));
        assert!(schemas.contains_key("UpdateTask"));
        assert!(schemas.contains_key("ErrorResponse"));
    }
}
