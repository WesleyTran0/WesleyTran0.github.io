use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use axum_login::AuthSession;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use crate::{
    common::{
        error::{AppError, FieldError},
        extract::AppJson,
        state::AppState,
    },
    middleware::auth::Backend,
    models::task::Task,
};

#[derive(Serialize, ToSchema)]
struct TaskResponse {
    id: Uuid,
    title: String,
    done: bool,
    due_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
}

impl From<Task> for TaskResponse {
    fn from(task: Task) -> Self {
        Self {
            id: task.id,
            title: task.title,
            done: task.done,
            due_at: task.due_at,
            created_at: task.created_at,
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
struct CreateTaskRequest {
    title: String,
    due_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
struct UpdateTaskRequest {
    title: Option<String>,
    done: Option<bool>,
    due_at: Option<DateTime<Utc>>,
}

fn validate_title(title: &str) -> Result<(), AppError> {
    let title_len = title.trim().chars().count();
    if !(1..=200).contains(&title_len) {
        Err(AppError::Validation(vec![FieldError {
            field: "title".to_string(),
            message: "Title must be between 1 and 200 characters".to_string(),
        }]))
    } else {
        Ok(())
    }
}

/// Create a task for the current user
#[utoipa::path(
    post,
    path = "/tasks",
    request_body = CreateTaskRequest,
    responses(
        (status = 201, description = "Task created successfully", body = TaskResponse),
        (status = 400, description = "Unknown fields"),
        (status = 401, description = "Not logged in"),
        (status = 422, description = "Bad title")
    ),
)]
async fn create_task(
    auth_session: AuthSession<Backend>,
    State(state): State<AppState>,
    AppJson(request): AppJson<CreateTaskRequest>,
) -> Result<(StatusCode, Json<TaskResponse>), AppError> {
    let user = auth_session.user().await.ok_or(AppError::Unauthorized)?;
    validate_title(&request.title)?;
    let task = Task::create(&state.pool, &user.id, request.title.trim(), request.due_at).await?;
    Ok((StatusCode::CREATED, Json(TaskResponse::from(task))))
}

/// List the current user's tasks
#[utoipa::path(
    get,
    path = "/tasks",
    responses(
        (status = 200, description = "The user's tasks, oldest first", body = Vec<TaskResponse>),
        (status = 401, description = "Not logged in")
    ),
)]
async fn list_tasks(
    auth_session: AuthSession<Backend>,
    State(state): State<AppState>,
) -> Result<Json<Vec<TaskResponse>>, AppError> {
    let user = auth_session.user().await.ok_or(AppError::Unauthorized)?;
    let tasks = Task::list_for_user(&state.pool, &user.id).await?;
    Ok(Json(tasks.into_iter().map(TaskResponse::from).collect()))
}

/// Updates a task with new fields
#[utoipa::path(
    patch,
    path = "/tasks/{id}",
    params(("id" = Uuid, Path, description = "Task id")),
    request_body = UpdateTaskRequest,
    responses(
        (status = 200, description = "Task updated successfully", body = TaskResponse),
        (status = 400, description = "Unknown fields"),
        (status = 401, description = "Not logged in"),
        (status = 404, description = "Task not found"),
        (status = 422, description = "Bad title")
    ),
)]
async fn update_task(
    auth_session: AuthSession<Backend>,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    AppJson(request): AppJson<UpdateTaskRequest>,
) -> Result<Json<TaskResponse>, AppError> {
    let user = auth_session.user().await.ok_or(AppError::Unauthorized)?;
    if let Some(title) = &request.title {
        validate_title(title)?;
    }
    let task = Task::update(
        &state.pool,
        &id,
        &user.id,
        request.title.as_deref().map(str::trim),
        request.done,
        request.due_at,
    )
    .await?
    .ok_or(AppError::NotFound)?;
    Ok(Json(TaskResponse::from(task)))
}

/// Delete a task for the current user
#[utoipa::path(
    delete,
    path = "/tasks/{id}",
    params(("id" = Uuid, Path, description = "Task id")),
    responses(
        (status = 204, description = "Task deleted successfully"),
        (status = 400, description = "Unknown fields"),
        (status = 401, description = "Not logged in"),
        (status = 404, description = "Task not found"),
    ),
)]
async fn delete_task(
    auth_session: AuthSession<Backend>,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let user = auth_session.user().await.ok_or(AppError::Unauthorized)?;
    if Task::delete(&state.pool, &id, &user.id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::NotFound)
    }
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_tasks, create_task))
        .routes(routes!(update_task, delete_task))
}
