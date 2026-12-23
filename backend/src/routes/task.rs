use utoipa_axum::router::OpenApiRouter;

use crate::common::state::AppState;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
}
