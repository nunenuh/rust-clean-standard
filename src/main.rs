//! Wiring only: read the mode and settings, connect, then run that mode (ADR-0001).

use std::fmt::Display;
use std::sync::Arc;

use app::dbase;
use app::modules::{notes, tags};
use app::platform::config::{self, Mode, Settings};
use app::platform::{logging, shutdown};
use app::router::{self, Modules};
use app::shared::clock::SystemClock;

#[tokio::main]
async fn main() {
    logging::init();
    let version = config::app_version();
    let mode = Mode::parse(std::env::var("APP_MODE").ok().as_deref())
        .unwrap_or_else(|err| exit(2, "invalid configuration", err));
    let settings = Settings::from_env().unwrap_or_else(|err| exit(2, "invalid configuration", err));
    tracing::info!(?mode, %version, ?settings, "starting");

    let db = dbase::connect(&settings.database_url)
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
            let clock = Arc::new(SystemClock);
            let modules = Modules {
                notes: notes::NotesUseCase::new(notes::NotesStore::new(db.clone()), clock.clone()),
                tags: tags::TagsUseCase::new(tags::TagsStore::new(db), clock),
            };
            let listener = tokio::net::TcpListener::bind(("0.0.0.0", settings.port))
                .await
                .unwrap_or_else(|err| exit(1, "could not bind", err));
            tracing::info!(port = settings.port, "api listening");
            if let Err(err) =
                router::serve(listener, router::api(version, modules), shutdown::signal()).await
            {
                exit(1, "api stopped with an error", err);
            }
        }
    }
}

fn exit(code: i32, what: &str, err: impl Display) -> ! {
    tracing::error!(error = %err, "{what}");
    std::process::exit(code)
}
