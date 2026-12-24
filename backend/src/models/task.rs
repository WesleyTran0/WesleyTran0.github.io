use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

pub(crate) struct Task {
    pub(crate) id: Uuid,
    #[expect(dead_code, reason = "field used by sql returning the `Task` struct")]
    pub(crate) user_id: Uuid,
    pub(crate) title: String,
    pub(crate) done: bool,
    pub(crate) due_at: Option<DateTime<Utc>>,
    pub(crate) created_at: DateTime<Utc>,
}

impl Task {
    pub(crate) async fn create(
        pool: &PgPool,
        user_id: &Uuid,
        title: &str,
        due_at: Option<DateTime<Utc>>,
    ) -> Result<Self, sqlx::Error> {
        sqlx::query_as!(
            Task,
            "insert into tasks (user_id, title, due_at) values ($1, $2, $3) returning *",
            user_id,
            title,
            due_at
        )
        .fetch_one(pool)
        .await
    }

    pub(crate) async fn delete(
        pool: &PgPool,
        id: &Uuid,
        user_id: &Uuid,
    ) -> Result<bool, sqlx::Error> {
        let result = sqlx::query!(
            "delete from tasks where id = $1 and user_id = $2",
            id,
            user_id
        )
        .execute(pool)
        .await?;
        Ok(result.rows_affected() == 1)
    }

    pub(crate) async fn list_for_user(
        pool: &PgPool,
        user_id: &Uuid,
    ) -> Result<Vec<Self>, sqlx::Error> {
        sqlx::query_as!(
            Task,
            "select * from tasks where user_id = $1 order by created_at",
            user_id
        )
        .fetch_all(pool)
        .await
    }

    pub(crate) async fn update(
        pool: &PgPool,
        id: &Uuid,
        user_id: &Uuid,
        title: Option<&str>,
        done: Option<bool>,
        due_at: Option<DateTime<Utc>>,
    ) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as!(
            Task,
            "update tasks set title = coalesce($3, title), done = coalesce($4, done), due_at = coalesce($5, due_at) where id = $1 and user_id = $2 returning *",
            id,
            user_id,
            title,
            done,
            due_at
        )
        .fetch_optional(pool)
        .await
    }
}
