use axum::{Json, extract::State, http::StatusCode};
use axum_login::AuthSession;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use crate::{
    common::{
        error::{AppError, FieldError},
        state::AppState,
    },
    middleware::auth::Backend,
    models::{email_verification::EmailVerification, user::User},
};

#[derive(Serialize, ToSchema)]
struct UserResponse {
    id: Uuid,
    email: String,
    email_verified: bool,
    created_at: DateTime<Utc>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
struct SignupRequest {
    email: String,
    password: String,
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

impl SignupRequest {
    fn validate(&self) -> Result<(), AppError> {
        let mut errors: Vec<FieldError> = Vec::new();
        let email = self.email.trim();
        let password = &self.password;
        if !email.contains("@") {
            errors.push(FieldError {
                field: "email".to_string(),
                message: "email must contain an '@'".to_string(),
            })
        }
        if email.len() > 254 {
            errors.push(FieldError {
                field: "email".to_string(),
                message: "email must be less than than 254 characters".to_string(),
            })
        }
        if password.chars().count() < 8 {
            errors.push(FieldError {
                field: "password".to_string(),
                message: "password must be at least 8 characters long".to_string(),
            })
        }
        if password.chars().count() > 128 {
            errors.push(FieldError {
                field: "password".to_string(),
                message: "password must be less than 128 characters long".to_string(),
            })
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(AppError::Validation(errors))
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

/// This is a signup path to allow users to create an account and send a verification email
#[utoipa::path(
    post,
    path = "/auth/signup",
    request_body = SignupRequest,
    responses(
        (status = 202, description = "Signup accepted; check email to verify"),
        (status = 422, description = "Bad Input")
    ),
)]
async fn signup(
    State(state): State<AppState>,
    Json(body): Json<SignupRequest>,
) -> Result<StatusCode, AppError> {
    body.validate()?;
    let password_hash =
        tokio::task::spawn_blocking(move || password_auth::generate_hash(body.password))
            .await
            .map_err(|e| AppError::Internal(e.into()))?;

    match User::create(&state.pool, body.email.trim(), &password_hash).await {
        Ok(user) => {
            let token = EmailVerification::create(&state.pool, &user.id).await?;
            // shortcut: link is logged instead of emailed, email sender should replace this
            tracing::info!("http://localhost:8080/v1/auth/verify?token={token}");
        }
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            tracing::debug!("email already exists")
        }
        Err(e) => return Err(e.into()),
    };

    Ok(StatusCode::ACCEPTED)
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(me))
        .routes(routes!(signup))
}
