use chrono::{DateTime, Utc};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

pub(crate) struct EmailVerification {
    #[expect(dead_code, reason = "field used by sql returning the `Task` struct")]
    pub(crate) token_hash: String,
    pub(crate) user_id: Uuid,
    #[expect(dead_code, reason = "field used by sql returning the `Task` struct")]
    pub(crate) expires_at: DateTime<Utc>,
}

fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

impl EmailVerification {
    pub(crate) async fn create(pool: &PgPool, user_id: &Uuid) -> Result<String, sqlx::Error> {
        let raw = Uuid::new_v4().to_string();
        sqlx::query!(
            "insert into email_verifications (token_hash, user_id, expires_at) values ($1, $2, now() + interval '24 hours')",
            hash_token(&raw),
            user_id
        )
        .execute(pool)
        .await?;
        Ok(raw)
    }

    pub(crate) async fn consume(pool: &PgPool, token: &str) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as!(
            EmailVerification,
            "delete from email_verifications where token_hash = $1 and expires_at > now() returning *",
            hash_token(token)
        )
        .fetch_optional(pool)
        .await
    }
}
