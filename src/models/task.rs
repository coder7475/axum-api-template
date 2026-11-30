// src/models/task.rs
// This module defines the Task struct and related types

use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use sqlx::FromRow;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

// TaskStatus enum represents the possible states of a task
// Derive macros provide serialization and database mapping
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq, ToSchema)]
#[serde(rename_all = "lowercase")]
#[sqlx(type_name = "task_status", rename_all = "lowercase")]
pub enum TaskStatus {
    Pending,
    InProgress,
    Completed,
}

// Task struct represents a single task in our system
// FromRow allows automatic mapping from database rows
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct Task {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub status: TaskStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// CreateTask is used for incoming POST requests
// We don't need id or timestamps - those are generated server-side
#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateTask {
    pub title: String,
    pub description: Option<String>,
}

/// Deserializes an optional nullable field so omitted (`None`) is distinct from explicit `null` (`Some(None)`).
fn deserialize_double_option<'de, T, D>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    Deserialize::deserialize(deserializer).map(Some)
}

// UpdateTask supports partial updates via PATCH requests
// All fields are optional since we may only update some
#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateTask {
    pub title: Option<String>,
    #[serde(default, deserialize_with = "deserialize_double_option")]
    #[schema(value_type = Option<String>)]
    pub description: Option<Option<String>>,
    pub status: Option<TaskStatus>,
}

/// Query parameters for paginated list endpoints.
#[derive(Debug, Deserialize, IntoParams)]
pub struct PaginationQuery {
    /// Maximum number of items to return (default: 50, max: 100).
    pub limit: Option<i64>,
    /// Number of items to skip (default: 0).
    pub offset: Option<i64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_status_serializes_lowercase() {
        let json = serde_json::to_string(&TaskStatus::InProgress).expect("serialize status");
        assert_eq!(json, "\"inprogress\"");

        let parsed: TaskStatus = serde_json::from_str("\"pending\"").expect("deserialize status");
        assert_eq!(parsed, TaskStatus::Pending);
    }

    #[test]
    fn create_task_deserializes() {
        let input: CreateTask =
            serde_json::from_str(r#"{"title":"Write tests"}"#).expect("deserialize CreateTask");
        assert_eq!(input.title, "Write tests");
        assert!(input.description.is_none());
    }

    #[test]
    fn update_task_distinguishes_omitted_and_null_description() {
        let omitted: UpdateTask = serde_json::from_str(r#"{}"#).expect("deserialize omitted");
        assert_eq!(omitted.description, None);

        let cleared: UpdateTask =
            serde_json::from_str(r#"{"description": null}"#).expect("deserialize null");
        assert_eq!(cleared.description, Some(None));

        let updated: UpdateTask =
            serde_json::from_str(r#"{"description": "new"}"#).expect("deserialize string");
        assert_eq!(updated.description, Some(Some("new".to_string())));
    }
}
