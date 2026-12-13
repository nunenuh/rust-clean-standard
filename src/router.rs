//! Wiring: builds every module, adapts modules to each other's ports, mounts the routes
//! behind auth and the middleware stack. May use anything. App state lives here, not in
//! `platform/`, because it holds module use cases (ADR-0002).

use std::future::Future;
use std::sync::Arc;

use async_trait::async_trait;
use axum::Router;
use axum::middleware::from_fn_with_state;
use rust_decimal::Decimal;
use sea_orm::DatabaseConnection;
use tokio::net::TcpListener;

use crate::dbase;
use crate::modules::{counters, health, notes, pricing, tags};
use crate::shared::clock::Clock;
use crate::shared::error::InfraError;
use crate::shared::http::auth::{ApiTokens, require_token};
use crate::shared::http::stack::{HttpLimits, harden};
use crate::shared::ids::Ids;

/// One use case per module, built once.
pub struct Modules {
    pub notes: notes::NotesUseCase,
    pub tags: tags::TagsUseCase,
    pub counters: counters::CountersUseCase,
    pub pricing: pricing::PricingUseCase,
}

/// What every module is built from. `main.rs` passes the real clock and ids; tests fakes.
pub fn modules(db: &DatabaseConnection, clock: Arc<dyn Clock>, ids: Arc<dyn Ids>) -> Modules {
    let tags = tags::TagsUseCase::new(tags::TagsStore::new(db.clone()), clock.clone());
    Modules {
        notes: notes::NotesUseCase::new(
            notes::NotesStore::new(db.clone()),
            Arc::new(TagsForNotes(tags.clone())),
            clock.clone(),
            ids,
        ),
        counters: counters::CountersUseCase::new(counters::CountersStore::new(db.clone()), clock),
        pricing: pricing::PricingUseCase::new(Decimal::new(10, 2)),
        tags,
    }
}

/// Everything outside the modules that the api needs.
pub struct Edge {
    pub version: String,
    pub limits: HttpLimits,
    pub tokens: ApiTokens,
    pub probe: Arc<dyn health::Probe>,
}

/// The full api: `/health` and `/ready` open, every module route behind the bearer token,
/// all of it inside the middleware stack.
pub fn api(edge: Edge, modules: Modules) -> Router {
    let protected = Router::new()
        .merge(notes::routes(modules.notes))
        .merge(tags::routes(modules.tags))
        .merge(counters::routes(modules.counters))
        .merge(pricing::routes(modules.pricing))
        .route_layer(from_fn_with_state(edge.tokens, require_token));
    harden(
        health::routes(edge.version, edge.probe).merge(protected),
        &edge.limits,
    )
}

/// Serves `app` on `listener` until `shutdown` completes.
pub async fn serve(
    listener: TcpListener,
    app: Router,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown)
        .await
}

/// Adapter: the tags module answers the notes module's `TagDirectory` port (ADR-0011).
struct TagsForNotes(tags::TagsUseCase);

#[async_trait]
impl notes::TagDirectory for TagsForNotes {
    async fn missing(&self, names: &[String]) -> Result<Vec<String>, InfraError> {
        self.0.missing(names).await.map_err(InfraError::new)
    }
}

/// Adapter: readiness = Postgres answers.
pub struct DbProbe(pub DatabaseConnection);

#[async_trait]
impl health::Probe for DbProbe {
    async fn ready(&self) -> Result<(), InfraError> {
        dbase::ping(&self.0).await.map_err(InfraError::new)
    }
}
