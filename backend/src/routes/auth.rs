use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
    response::Redirect,
};
use axum_login::AuthSession;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use crate::{
    common::{
        error::{AppError, FieldError},
        extract::{AppJson, AppQuery},
        state::AppState,
    },
    middleware::auth::{Backend, LoginCredentials},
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

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
struct VerifyParams {
    token: String,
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
        let pass_len = password.chars().count();
        if !email.contains("@") {
            errors.push(FieldError {
                field: "email".to_string(),
                message: "email must contain an '@'".to_string(),
            })
        }
        if email.len() > 254 {
            errors.push(FieldError {
                field: "email".to_string(),
                message: "email must be at most 254 characters".to_string(),
            })
        }
        if pass_len < 8 {
            errors.push(FieldError {
                field: "password".to_string(),
                message: "password must be at least 8 characters long".to_string(),
            })
        }
        if pass_len > 128 {
            errors.push(FieldError {
                field: "password".to_string(),
                message: "password must be at most 128 characters".to_string(),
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
        (status = 409, description = "Email already registered"),
        (status = 422, description = "Bad Input")
    ),
)]
async fn signup(
    State(state): State<AppState>,
    AppJson(body): AppJson<SignupRequest>,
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
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => return Err(AppError::Conflict),
        Err(e) => return Err(e.into()),
    };

    Ok(StatusCode::ACCEPTED)
}

/// This allows users to verify their account using the verification email
#[utoipa::path(
    get,
    path = "/auth/verify",
    params(VerifyParams),
    responses(
        (status = 303, description = "Verified; redirects to the frontend"),
        (status = 422, description = "Token invalid, expired, or already used")
    ),
)]
async fn verify(
    State(state): State<AppState>,
    AppQuery(params): AppQuery<VerifyParams>,
) -> Result<Redirect, AppError> {
    let verification = EmailVerification::consume(&state.pool, &params.token)
        .await?
        .ok_or(AppError::NotFound)?;
    User::mark_verified(&state.pool, &verification.user_id).await?;
    Ok(Redirect::to(&format!(
        "{}/login?verified=1",
        state.config.frontend_origin
    )))
}

/// Logs the user into an account that has been verified using the given credentials
#[utoipa::path(
    post,
    path = "/auth/login",
    request_body = LoginCredentials,
    responses(
        (status = 200, description = "Logged in; session cookie set", body = UserResponse),
        (status = 401, description = "Invalid email or password"),
        (status = 403, description = "Email not verified"),
    ),
)]
async fn login(
    auth_session: AuthSession<Backend>,
    AppJson(creds): AppJson<LoginCredentials>,
) -> Result<Json<UserResponse>, AppError> {
    let user = auth_session
        .authenticate(creds)
        .await?
        .ok_or(AppError::Unauthorized)?;
    if !user.email_verified {
        return Err(AppError::Forbidden);
    }
    auth_session.login(&user).await?;
    Ok(Json(user.into()))
}

/// Logs the current user out
#[utoipa::path(
    post,
    path = "/auth/logout",
    responses(
        (status = 204, description = "Logged out; session cleared"),
    ),
)]
async fn logout(auth_session: AuthSession<Backend>) -> Result<StatusCode, AppError> {
    auth_session.logout().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(me))
        .routes(routes!(signup))
        .routes(routes!(verify))
        .routes(routes!(login))
        .routes(routes!(logout))
}
