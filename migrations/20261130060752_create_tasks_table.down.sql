-- Revert migration script: drop indexes, tasks table, and task_status enum
DROP INDEX IF EXISTS idx_tasks_created_at;
DROP INDEX IF EXISTS idx_tasks_status;
DROP TABLE IF EXISTS tasks;
DROP TYPE IF EXISTS task_status;
