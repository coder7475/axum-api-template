// src/db/tasks.rs
// Database operations for tasks

use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::models::task::{CreateTask, Task, TaskStatus, UpdateTask};

// TaskRepository encapsulates all database operations for tasks
// Using a struct allows for easier testing with mocks
#[derive(Clone)]
pub struct TaskRepository {
    pool: PgPool,
}

impl TaskRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Verifies that PostgreSQL is reachable.
    pub async fn health_check(&self) -> AppResult<()> {
        sqlx::query("SELECT 1").execute(&self.pool).await?;
        Ok(())
    }

    // Retrieve paginated tasks from the database
    pub async fn get_all(&self, limit: i64, offset: i64) -> AppResult<Vec<Task>> {
        let tasks = sqlx::query_as::<_, Task>(
            r#"
            SELECT id, title, description, status, created_at, updated_at
            FROM tasks
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(tasks)
    }

    // Get a single task by ID
    pub async fn get_by_id(&self, id: Uuid) -> AppResult<Task> {
        sqlx::query_as::<_, Task>(
            r#"
            SELECT id, title, description, status, created_at, updated_at
            FROM tasks
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Task with id {} not found", id)))
    }

    // Create a new task
    // UUID and timestamps are generated server-side for consistency
    pub async fn create(&self, input: CreateTask) -> AppResult<Task> {
        let now = Utc::now();
        let id = Uuid::new_v4();

        let task = sqlx::query_as::<_, Task>(
            r#"
            INSERT INTO tasks (id, title, description, status, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING id, title, description, status, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(&input.title)
        .bind(&input.description)
        .bind(TaskStatus::Pending)
        .bind(now)
        .bind(now)
        .fetch_one(&self.pool)
        .await?;

        Ok(task)
    }

    // Update an existing task
    // Supports partial updates and clearing description via explicit null
    pub async fn update(&self, id: Uuid, input: UpdateTask) -> AppResult<Task> {
        let now = Utc::now();
        let update_description = input.description.is_some();
        let description_value = input.description.as_ref().and_then(|d| d.as_deref());

        sqlx::query_as::<_, Task>(
            r#"
            UPDATE tasks
            SET
                title = COALESCE($2, title),
                description = CASE WHEN $3 THEN $4 ELSE description END,
                status = COALESCE($5, status),
                updated_at = $6
            WHERE id = $1
            RETURNING id, title, description, status, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(&input.title)
        .bind(update_description)
        .bind(description_value)
        .bind(&input.status)
        .bind(now)
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Task with id {} not found", id)))
    }

    // Delete a task by ID
    // Returns true if a task was deleted, false if not found
    pub async fn delete(&self, id: Uuid) -> AppResult<bool> {
        let result = sqlx::query("DELETE FROM tasks WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}
