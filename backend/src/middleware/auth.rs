use axum_login::AuthnBackend;
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;

use crate::{common::error::AppError, models::user::User};

#[derive(Clone)]
pub(crate) struct Backend {
    pub(crate) pool: PgPool,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct LoginCredentials {
    email: String,
    password: String,
}

#[derive(thiserror::Error, Debug)]
pub(crate) enum BackendError {
    #[error(transparent)]
    Sqlx(#[from] sqlx::Error),
    #[error(transparent)]
    TaskJoin(#[from] tokio::task::JoinError),
}

impl From<axum_login::Error<Backend>> for AppError {
    fn from(error: axum_login::Error<Backend>) -> Self {
        AppError::Internal(error.into())
    }
}

impl AuthnBackend for Backend {
    type User = User;

    type Credentials = LoginCredentials;

    type Error = BackendError;

    async fn authenticate(
        &self,
        creds: Self::Credentials,
    ) -> Result<Option<Self::User>, Self::Error> {
        let Some(user) = User::find_by_email(&self.pool, &creds.email.trim()).await? else {
            return Ok(None);
        };
        Ok(tokio::task::spawn_blocking(move || {
            password_auth::verify_password(creds.password, &user.password_hash)
                .is_ok()
                .then_some(user)
        })
        .await?)
    }

    async fn get_user(
        &self,
        user_id: &axum_login::UserId<Self>,
    ) -> Result<Option<Self::User>, Self::Error> {
        Ok(User::find_by_id(&self.pool, user_id).await?)
    }
}
