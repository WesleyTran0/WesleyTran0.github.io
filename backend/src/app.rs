use axum::{
    Router,
    http::{HeaderValue, Method, header},
};
use axum_login::AuthManagerLayerBuilder;
use tower_http::trace::TraceLayer;
use tower_sessions::{
    Expiry, SessionManagerLayer,
    cookie::{SameSite, time::SignedDuration},
};
use tower_sessions_sqlx_store::PostgresStore;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_swagger_ui::SwaggerUi;

use crate::{common::state::AppState, docs::ApiDoc, middleware::auth::Backend, routes};

pub fn build(state: AppState) -> Router<()> {
    let (plain, spec) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .nest("/v1", routes::router())
        .split_for_parts();
    let store = PostgresStore::new(state.pool.clone());
    let backend = Backend {
        pool: state.pool.clone(),
    };
    let session_manager_layer = SessionManagerLayer::new(store)
        .with_secure(state.config.frontend_origin.starts_with("https://"))
        .with_same_site(SameSite::Lax)
        .with_expiry(Expiry::OnInactivity(SignedDuration::days(30)));
    let cors_layer = tower_http::cors::CorsLayer::new()
        .allow_origin(
            state
                .config
                .frontend_origin
                .parse::<HeaderValue>()
                .expect("Failed to parse frontend_origin into HeaderValue"),
        )
        .allow_credentials(true)
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE]);
    let auth_layer = AuthManagerLayerBuilder::new(backend, session_manager_layer).build();

    plain
        .merge(SwaggerUi::new("/docs").url("/openapi.json", spec))
        .layer(auth_layer)
        .with_state(state)
        .layer(cors_layer)
        .layer(
            TraceLayer::new_for_http().make_span_with(|req: &axum::extract::Request| {
                tracing::debug_span!(
                    "request", 
                    method = %req.method(), 
                    path = %req.uri().path())
            }),
        )
}
