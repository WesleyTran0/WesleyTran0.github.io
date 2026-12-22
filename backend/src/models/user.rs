use std::fmt::Debug;

use axum_login::AuthUser;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub(crate) struct User {
    pub(crate) id: Uuid,
    pub(crate) email: String,
    pub(crate) password_hash: String,
    pub(crate) email_verified: bool,
    pub(crate) created_at: DateTime<Utc>,
}

impl Debug for User {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("User")
            .field("id", &self.id)
            .field("email", &self.email)
            .field("password_hash", &"[redacted]")
            .field("email_verified", &self.email_verified)
            .field("created_at", &self.created_at)
            .finish()
    }
}

impl AuthUser for User {
    type Id = Uuid;

    fn id(&self) -> Self::Id {
        self.id
    }

    fn session_auth_hash(&self) -> &[u8] {
        self.password_hash.as_bytes()
    }
}

impl User {
    pub async fn create(
        pool: &PgPool,
        email: &str,
        password_hash: &str,
    ) -> Result<Self, sqlx::Error> {
        sqlx::query_as!(
            User,
            "insert into users (email, password_hash) values ($1, $2) returning *",
            email,
            password_hash,
        )
        .fetch_one(pool)
        .await
    }

    pub async fn find_by_email(pool: &PgPool, email: &str) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as!(User, "select * from users where email = $1", email)
            .fetch_optional(pool)
            .await
    }

    pub async fn find_by_id(pool: &PgPool, id: &Uuid) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as!(User, "select * from users where id = $1", id)
            .fetch_optional(pool)
            .await
    }

    pub async fn mark_verified(pool: &PgPool, id: &Uuid) -> Result<(), sqlx::Error> {
        sqlx::query!("update users set email_verified = true where id = $1", id)
            .execute(pool)
            .await?;
        Ok(())
    }
}
