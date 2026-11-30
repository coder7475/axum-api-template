// src/handlers/tasks.rs
// HTTP request handlers for task operations

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::db::tasks::TaskRepository;
use crate::error::{AppError, AppResult, ErrorResponse};
use crate::models::task::{CreateTask, Task, UpdateTask};

// AppState holds shared application state
// Clone is cheap because PgPool uses Arc internally
#[derive(Clone)]
pub struct AppState {
    pub task_repo: TaskRepository,
}

// GET / - Service info
#[utoipa::path(
    get,
    path = "/",
    tag = "health",
    responses(
        (status = 200, description = "Service metadata and available endpoints")
    )
)]
pub async fn root() -> Json<Value> {
    Json(json!({
        "service": env!("CARGO_PKG_NAME"),
        "version": env!("CARGO_PKG_VERSION"),
        "status": "ok",
        "endpoints": [
            "GET /tasks",
            "POST /tasks",
            "GET /tasks/{id}",
            "PATCH /tasks/{id}",
            "DELETE /tasks/{id}"
        ]
    }))
}

// GET /tasks - List all tasks
#[utoipa::path(
    get,
    path = "/tasks",
    tag = "tasks",
    responses(
        (status = 200, description = "List all tasks", body = [Task]),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn list_tasks(State(state): State<AppState>) -> AppResult<Json<Vec<Task>>> {
    let tasks = state.task_repo.get_all().await?;
    Ok(Json(tasks))
}

// GET /tasks/{id} - Get a single task
#[utoipa::path(
    get,
    path = "/tasks/{id}",
    tag = "tasks",
    params(
        ("id" = Uuid, Path, description = "Task UUID")
    ),
    responses(
        (status = 200, description = "Task found", body = Task),
        (status = 404, description = "Task not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn get_task(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Task>> {
    let task = state.task_repo.get_by_id(id).await?;
    Ok(Json(task))
}

// POST /tasks - Create a new task
#[utoipa::path(
    post,
    path = "/tasks",
    tag = "tasks",
    request_body = CreateTask,
    responses(
        (status = 201, description = "Task created", body = Task),
        (status = 400, description = "Invalid input", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn create_task(
    State(state): State<AppState>,
    Json(input): Json<CreateTask>,
) -> AppResult<(StatusCode, Json<Task>)> {
    // Validate input
    if input.title.trim().is_empty() {
        return Err(AppError::BadRequest("Title cannot be empty".to_string()));
    }

    let task = state.task_repo.create(input).await?;

    // Return 201 Created with the new task
    Ok((StatusCode::CREATED, Json(task)))
}

// PATCH /tasks/{id} - Update a task
#[utoipa::path(
    patch,
    path = "/tasks/{id}",
    tag = "tasks",
    params(
        ("id" = Uuid, Path, description = "Task UUID")
    ),
    request_body = UpdateTask,
    responses(
        (status = 200, description = "Task updated", body = Task),
        (status = 400, description = "Invalid input", body = ErrorResponse),
        (status = 404, description = "Task not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn update_task(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateTask>,
) -> AppResult<Json<Task>> {
    // Validate title if provided
    if let Some(ref title) = input.title
        && title.trim().is_empty()
    {
        return Err(AppError::BadRequest("Title cannot be empty".to_string()));
    }

    let task = state.task_repo.update(id, input).await?;
    Ok(Json(task))
}

// DELETE /tasks/{id} - Delete a task
#[utoipa::path(
    delete,
    path = "/tasks/{id}",
    tag = "tasks",
    params(
        ("id" = Uuid, Path, description = "Task UUID")
    ),
    responses(
        (status = 204, description = "Task deleted"),
        (status = 404, description = "Task not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn delete_task(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    let deleted = state.task_repo.delete(id).await?;

    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::NotFound(format!("Task with id {} not found", id)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn root_returns_service_info() {
        let Json(body) = root().await;
        assert_eq!(body["service"], "axum-api");
        assert_eq!(body["status"], "ok");
        assert!(body["endpoints"].is_array());
    }
}
