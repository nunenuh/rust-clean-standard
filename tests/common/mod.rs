//! Test rig: a fresh, migrated database per test, dropped even when the test fails, and
//! the full api on top of it with a fixed clock, sequential ids and a known token.
//!
//! `APP_TEST_DATABASE_URL` is an admin URL on a LOCAL Postgres (`make test` starts one),
//! e.g. `postgres://postgres@localhost:5432/postgres`. Any other host is refused, except
//! `postgres`, the service name CI uses.
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::{TimeZone, Utc};
use http_body_util::BodyExt;
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, Statement};
use serde_json::Value;
use tower::ServiceExt;

use app::modules::health::Probe;
use app::router::{self, DbProbe, Edge, Modules};
use app::shared::clock::FixedClock;
use app::shared::error::InfraError;
use app::shared::http::auth::ApiTokens;
use app::shared::http::stack::HttpLimits;
use app::shared::ids::SequentialIds;

const LOCAL_HOSTS: [&str; 4] = ["localhost", "127.0.0.1", "::1", "postgres"];
pub const TOKEN: &str = "test-token-0123456789";
pub const BODY_LIMIT: usize = 4096;

fn host_of(url: &str) -> String {
    let rest = url.split("://").nth(1).unwrap_or(url);
    let authority = rest.split('/').next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or("");
    match host_port.strip_prefix('[') {
        Some(v6) => v6.split(']').next().unwrap_or("").to_string(),
        None => host_port.split(':').next().unwrap_or("").to_string(),
    }
}

fn admin_url() -> String {
    let var = "APP_TEST_DATABASE_URL";
    let url = std::env::var(var)
        .unwrap_or_else(|_| panic!("{var} is not set: run `make test` or see tests/common/mod.rs"));
    let host = host_of(&url);
    assert!(
        LOCAL_HOSTS.contains(&host.as_str()),
        "{var} points at '{host}': tests only run against local services"
    );
    url
}

pub struct TestDb {
    pub db: DatabaseConnection,
    admin_url: String,
    name: String,
}

impl TestDb {
    pub async fn new() -> Self {
        let admin_url = admin_url();
        let admin = app::dbase::connect_url(&admin_url)
            .await
            .expect("connect admin db");
        #[allow(clippy::disallowed_methods)] // test-only random name
        let name = format!("app_test_{}", uuid::Uuid::new_v4().simple());
        admin
            .execute_unprepared(&format!("CREATE DATABASE {name}"))
            .await
            .expect("create test db");
        let _ = admin.close().await;
        let (base, _) = admin_url
            .rsplit_once('/')
            .expect("admin url has a database");
        let db = app::dbase::connect_url(&format!("{base}/{name}"))
            .await
            .expect("connect test db");
        app::dbase::migrate(&db).await.expect("migrate test db");
        Self {
            db,
            admin_url,
            name,
        }
    }

    pub async fn count(&self, sql: &str) -> i64 {
        let row = self
            .db
            .query_one_raw(Statement::from_string(DbBackend::Postgres, sql))
            .await
            .expect("query")
            .expect("one row");
        row.try_get_by_index::<i64>(0).expect("i64 column")
    }

    pub async fn execute(&self, sql: &str) {
        self.db.execute_unprepared(sql).await.expect("execute");
    }
}

/// Drops the database on a thread of its own, so it runs even after a failed assert.
impl Drop for TestDb {
    fn drop(&mut self) {
        let (url, name) = (self.admin_url.clone(), self.name.clone());
        let _ = std::thread::spawn(move || {
            let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                return;
            };
            rt.block_on(async {
                if let Ok(admin) = app::dbase::connect_url(&url).await {
                    let _ = admin
                        .execute_unprepared(&format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)"))
                        .await;
                }
            });
        })
        .join();
    }
}

pub fn edge(db: &TestDb) -> Edge {
    Edge {
        version: "test".into(),
        limits: HttpLimits {
            request_timeout: Duration::from_secs(10),
            body_limit_bytes: BODY_LIMIT,
        },
        tokens: ApiTokens::parse(&format!("tester:{TOKEN}")).unwrap(),
        probe: Arc::new(DbProbe(db.db.clone())),
    }
}

pub fn fixed_clock() -> Arc<FixedClock> {
    Arc::new(FixedClock(
        Utc.with_ymd_and_hms(2026, 12, 13, 9, 0, 0).unwrap(),
    ))
}

pub fn modules(db: &TestDb) -> Modules {
    router::modules(&db.db, fixed_clock(), Arc::new(SequentialIds::default()))
}

/// The full api on this test's database.
pub fn app(db: &TestDb) -> Router {
    router::api(edge(db), modules(db))
}

/// Sends one request; returns the status and the JSON body (Null if not JSON).
pub async fn call(app: &Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

pub fn post(uri: &str, body: Value) -> Request<Body> {
    post_raw(uri, body.to_string())
}

pub fn post_raw(uri: &str, body: String) -> Request<Body> {
    Request::post(uri)
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {TOKEN}"))
        .body(Body::from(body))
        .unwrap()
}

pub fn get(uri: &str) -> Request<Body> {
    Request::get(uri)
        .header("authorization", format!("Bearer {TOKEN}"))
        .body(Body::empty())
        .unwrap()
}

/// A port fake that always fails, to test the infrastructure-error path.
pub struct BrokenTagDirectory;

#[async_trait]
impl app::modules::notes::TagDirectory for BrokenTagDirectory {
    async fn missing(&self, _: &[String]) -> Result<Vec<String>, InfraError> {
        Err(InfraError::msg("tags service down"))
    }
}

pub struct AlwaysReady;

#[async_trait]
impl Probe for AlwaysReady {
    async fn ready(&self) -> Result<(), InfraError> {
        Ok(())
    }
}

#[test]
fn host_parsing() {
    assert_eq!(
        host_of("postgres://postgres@localhost:5432/postgres"),
        "localhost"
    );
    assert_eq!(
        host_of("postgres://u:p@db.prod.example.com/x"),
        "db.prod.example.com"
    );
    assert_eq!(host_of("postgres://u@[::1]:5432/x"), "::1");
}
