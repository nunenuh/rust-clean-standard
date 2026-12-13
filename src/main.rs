//! Wiring only: read the mode and its settings, connect, run that mode, close the pool
//! (ADR-0001).

use std::fmt::Display;
use std::sync::Arc;

use app::dbase;
use app::platform::config::{self, ApiSettings, DbSettings, Mode};
use app::platform::{logging, shutdown};
use app::router::{self, DbProbe, Edge};
use app::shared::clock::SystemClock;
use app::shared::http::auth::ApiTokens;
use app::shared::http::stack::HttpLimits;
use app::shared::ids::RandomIds;

#[tokio::main]
async fn main() {
    logging::init();
    let version = config::app_version();
    let mode = Mode::parse(std::env::var("APP_MODE").ok().as_deref())
        .unwrap_or_else(|err| exit(2, "invalid configuration", err));
    let db_settings =
        DbSettings::from_env().unwrap_or_else(|err| exit(2, "invalid configuration", err));
    tracing::info!(?mode, %version, ?db_settings, "starting");

    let db = dbase::connect(&db_settings)
        .await
        .unwrap_or_else(|err| exit(1, "could not connect to the database", err));

    match mode {
        Mode::Migrate => {
            dbase::migrate(&db)
                .await
                .unwrap_or_else(|err| exit(1, "migrations failed", err));
            tracing::info!("migrations applied");
        }
        Mode::Api => {
            let settings =
                ApiSettings::from_env().unwrap_or_else(|err| exit(2, "invalid configuration", err));
            let tokens = ApiTokens::parse(&settings.api_tokens)
                .unwrap_or_else(|err| exit(2, "invalid configuration", err));
            tracing::info!(?settings, ?tokens, "api settings");
            let edge = Edge {
                version,
                limits: HttpLimits {
                    request_timeout: settings.request_timeout,
                    body_limit_bytes: settings.body_limit_bytes,
                },
                tokens,
                probe: Arc::new(DbProbe(db.clone())),
            };
            let modules = router::modules(&db, Arc::new(SystemClock), Arc::new(RandomIds));
            let listener = tokio::net::TcpListener::bind(("0.0.0.0", settings.port))
                .await
                .unwrap_or_else(|err| exit(1, "could not bind", err));
            tracing::info!(port = settings.port, "api listening");
            if let Err(err) =
                router::serve(listener, router::api(edge, modules), shutdown::signal()).await
            {
                tracing::error!(error = %err, "api stopped with an error");
            }
        }
    }
    if let Err(err) = db.close().await {
        tracing::warn!(error = %err, "closing the pool failed");
    }
    tracing::info!("stopped");
}

/// Boot failures only: nothing is running yet, so skipping destructors is safe.
fn exit(code: i32, what: &str, err: impl Display) -> ! {
    tracing::error!(error = %err, "{what}");
    std::process::exit(code)
}
