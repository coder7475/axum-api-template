// src/handlers/tasks.rs
// HTTP request handlers for task operations

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::db::tasks::TaskRepository;
use crate::error::{AppError, AppResult, ErrorResponse};
use crate::models::task::{CreateTask, PaginationQuery, Task, UpdateTask};

const MAX_TITLE_LENGTH: usize = 255;
const MAX_DESCRIPTION_LENGTH: usize = 10_000;
const DEFAULT_PAGE_LIMIT: i64 = 50;
const MAX_PAGE_LIMIT: i64 = 100;

// AppState holds shared application state
// Clone is cheap because PgPool uses Arc internally
#[derive(Clone)]
pub struct AppState {
    pub task_repo: TaskRepository,
}

fn normalize_title(title: &str) -> AppResult<String> {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return Err(AppError::BadRequest("Title cannot be empty".to_string()));
    }
    if trimmed.chars().count() > MAX_TITLE_LENGTH {
        return Err(AppError::BadRequest(format!(
            "Title must not exceed {MAX_TITLE_LENGTH} characters"
        )));
    }
    Ok(trimmed.to_string())
}

fn validate_description(description: Option<&str>) -> AppResult<()> {
    if let Some(desc) = description
        && desc.chars().count() > MAX_DESCRIPTION_LENGTH
    {
        return Err(AppError::BadRequest(format!(
            "Description must not exceed {MAX_DESCRIPTION_LENGTH} characters"
        )));
    }
    Ok(())
}

fn normalize_pagination(query: PaginationQuery) -> AppResult<(i64, i64)> {
    let limit = query.limit.unwrap_or(DEFAULT_PAGE_LIMIT);
    let offset = query.offset.unwrap_or(0);

    if limit < 1 {
        return Err(AppError::BadRequest("limit must be at least 1".to_string()));
    }
    if offset < 0 {
        return Err(AppError::BadRequest(
            "offset must be non-negative".to_string(),
        ));
    }

    Ok((limit.min(MAX_PAGE_LIMIT), offset))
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
            "GET /health",
            "GET /health/live",
            "GET /health/ready",
            "GET /tasks",
            "POST /tasks",
            "GET /tasks/{id}",
            "PATCH /tasks/{id}",
            "DELETE /tasks/{id}"
        ]
    }))
}

// GET /health/live - Liveness probe (process-only, no database check)
#[utoipa::path(
    get,
    path = "/health/live",
    tag = "health",
    responses(
        (status = 200, description = "Service process is alive")
    )
)]
pub async fn liveness() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}

// GET /health & GET /health/ready - Readiness check including database connectivity
#[utoipa::path(
    get,
    path = "/health",
    tag = "health",
    responses(
        (status = 200, description = "Service and database are ready"),
        (status = 503, description = "Database unavailable", body = ErrorResponse)
    )
)]
pub async fn health(State(state): State<AppState>) -> AppResult<Json<Value>> {
    state.task_repo.health_check().await.map_err(|err| {
        tracing::error!("Readiness check failed: {:?}", err);
        AppError::ServiceUnavailable("Database unavailable".to_string())
    })?;
    Ok(Json(json!({
        "status": "ok",
        "database": "connected"
    })))
}

// GET /tasks - List paginated tasks
#[utoipa::path(
    get,
    path = "/tasks",
    tag = "tasks",
    params(PaginationQuery),
    responses(
        (status = 200, description = "List paginated tasks", body = [Task]),
        (status = 400, description = "Invalid pagination parameters", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn list_tasks(
    State(state): State<AppState>,
    Query(pagination): Query<PaginationQuery>,
) -> AppResult<Json<Vec<Task>>> {
    let (limit, offset) = normalize_pagination(pagination)?;
    let tasks = state.task_repo.get_all(limit, offset).await?;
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
    Json(mut input): Json<CreateTask>,
) -> AppResult<(StatusCode, Json<Task>)> {
    input.title = normalize_title(&input.title)?;
    validate_description(input.description.as_deref())?;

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
    Json(mut input): Json<UpdateTask>,
) -> AppResult<Json<Task>> {
    if let Some(ref mut title) = input.title {
        *title = normalize_title(title)?;
    }
    if let Some(Some(ref description)) = input.description {
        validate_description(Some(description))?;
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

    #[test]
    fn normalize_title_trims_and_rejects_empty_and_overlong() {
        assert!(matches!(
            normalize_title("   "),
            Err(AppError::BadRequest(_))
        ));
        let too_long = "a".repeat(MAX_TITLE_LENGTH + 1);
        assert!(matches!(
            normalize_title(&too_long),
            Err(AppError::BadRequest(_))
        ));
        let padded_max = format!("  {}  ", "a".repeat(MAX_TITLE_LENGTH));
        assert_eq!(
            normalize_title(&padded_max).expect("trimmed max-length title"),
            "a".repeat(MAX_TITLE_LENGTH)
        );
    }

    #[test]
    fn validate_description_rejects_overlong() {
        assert!(validate_description(None).is_ok());
        assert!(validate_description(Some("short")).is_ok());
        let too_long = "a".repeat(MAX_DESCRIPTION_LENGTH + 1);
        assert!(matches!(
            validate_description(Some(&too_long)),
            Err(AppError::BadRequest(_))
        ));
    }

    #[test]
    fn normalize_pagination_validates_and_clamps() {
        assert_eq!(
            normalize_pagination(PaginationQuery {
                limit: None,
                offset: None
            })
            .expect("defaults"),
            (DEFAULT_PAGE_LIMIT, 0)
        );
        assert_eq!(
            normalize_pagination(PaginationQuery {
                limit: Some(500),
                offset: Some(10)
            })
            .expect("clamped"),
            (MAX_PAGE_LIMIT, 10)
        );
        assert!(matches!(
            normalize_pagination(PaginationQuery {
                limit: Some(0),
                offset: None
            }),
            Err(AppError::BadRequest(_))
        ));
        assert!(matches!(
            normalize_pagination(PaginationQuery {
                limit: None,
                offset: Some(-1)
            }),
            Err(AppError::BadRequest(_))
        ));
    }
}
