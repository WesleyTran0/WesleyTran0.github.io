use utoipa_axum::router::OpenApiRouter;

use crate::common::state::AppState;

mod auth;
mod health;
mod task;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .merge(health::router())
        .merge(auth::router())
        .merge(task::router())
}
