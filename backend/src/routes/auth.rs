use axum::Json;
use axum_login::AuthSession;
use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use crate::{
    common::{error::AppError, state::AppState},
    middleware::auth::Backend,
    models::user::User,
};

#[derive(Serialize, ToSchema)]
struct UserResponse {
    id: Uuid,
    email: String,
    email_verified: bool,
    created_at: DateTime<Utc>,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            email: user.email,
            email_verified: user.email_verified,
            created_at: user.created_at,
        }
    }
}

/// This is a user query to access the information of the current user
#[utoipa::path(
    get,
    path = "/me",
    responses(
        (status = 200, description = "User reported successfully", body = UserResponse),
        (status = 401, description = "Not logged in")
    ),
)]
async fn me(auth_session: AuthSession<Backend>) -> Result<Json<UserResponse>, AppError> {
    let user = auth_session.user().await.ok_or(AppError::Unauthorized)?;
    Ok(Json(user.into()))
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(me))
}
