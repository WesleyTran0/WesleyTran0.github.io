use anyhow::Context;
use axum::http::HeaderValue;

pub struct Config {
    pub port: u16,
    pub database_url: String,
    pub frontend_origin: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        dotenvy::dotenv().ok();
        let port = match std::env::var("PORT") {
            Ok(port_str) => port_str
                .parse::<u16>()
                .context("PORT must be an integer between 0 and 65535.")?,
            Err(_) => 8080,
        };

        let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL must be set")?;
        let frontend_origin =
            std::env::var("FRONTEND_ORIGIN").context("FRONTEND_ORIGIN must be set")?;
        anyhow::ensure!(
            frontend_origin.starts_with("http://") || frontend_origin.starts_with("https://"),
            "FRONTEND_ORIGIN must start with http:// or https://, got {frontend_origin:?}"
        );
        anyhow::ensure!(
            !frontend_origin.ends_with('/'),
            "FRONTEND_ORIGIN must not end with '/', got {frontend_origin:?}"
        );
        frontend_origin
            .parse::<HeaderValue>()
            .context("FRONTEND_ORIGIN must be a valid header value")?;

        Ok(Config {
            port,
            database_url,
            frontend_origin,
        })
    }
}
