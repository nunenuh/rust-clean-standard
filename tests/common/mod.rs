//! Test rig: a fresh, migrated database per test.
//!
//! `APP_TEST_DATABASE_URL` is an admin URL on a LOCAL Postgres (`docker compose up -d db`),
//! e.g. `postgres://postgres@localhost:5432/postgres`. Each test creates and drops its own
//! `app_test_*` database; nothing shared is truncated. Any host that is not local is refused.
#![allow(dead_code)]

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::{TimeZone, Utc};
use http_body_util::BodyExt;
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, Statement};
use serde_json::Value;
use tower::ServiceExt;

use app::modules::{notes, tags};
use app::router::{self, Modules};
use app::shared::clock::FixedClock;

const LOCAL_HOSTS: [&str; 5] = ["localhost", "127.0.0.1", "::1", "db", "postgres"];

fn host_of(url: &str) -> String {
    let rest = url.split("://").nth(1).unwrap_or(url);
    let authority = rest.split('/').next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or("");
    match host_port.strip_prefix('[') {
        Some(v6) => v6.split(']').next().unwrap_or("").to_string(),
        None => host_port.split(':').next().unwrap_or("").to_string(),
    }
}

fn local_url(var: &str) -> String {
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
    admin: DatabaseConnection,
    name: String,
}

impl TestDb {
    pub async fn new() -> Self {
        let admin_url = local_url("APP_TEST_DATABASE_URL");
        let admin = app::dbase::connect(&admin_url)
            .await
            .expect("connect admin db");
        let name = format!("app_test_{}", uuid::Uuid::new_v4().simple());
        admin
            .execute_unprepared(&format!("CREATE DATABASE {name}"))
            .await
            .expect("create test db");
        let (base, _) = admin_url
            .rsplit_once('/')
            .expect("admin url has a database");
        let db = app::dbase::connect(&format!("{base}/{name}"))
            .await
            .expect("connect test db");
        app::dbase::migrate(&db).await.expect("migrate test db");
        Self { db, admin, name }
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

    pub async fn drop(self) {
        let _ = self.db.close().await;
        let _ = self
            .admin
            .execute_unprepared(&format!(
                "DROP DATABASE IF EXISTS {} WITH (FORCE)",
                self.name
            ))
            .await;
    }
}

/// The full api on this test's database, with the clock fixed at 2026-12-13T09:00:00Z.
pub fn app(db: &TestDb) -> Router {
    let clock = Arc::new(FixedClock(
        Utc.with_ymd_and_hms(2026, 12, 13, 9, 0, 0).unwrap(),
    ));
    router::api(
        "test".into(),
        Modules {
            notes: notes::NotesUseCase::new(notes::NotesStore::new(db.db.clone()), clock.clone()),
            tags: tags::TagsUseCase::new(tags::TagsStore::new(db.db.clone()), clock),
        },
    )
}

/// Sends one request; returns the status and the JSON body (Null if not JSON).
pub async fn call(app: &Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

pub fn post(uri: &str, body: Value) -> Request<Body> {
    Request::post(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

pub fn get(uri: &str) -> Request<Body> {
    Request::get(uri).body(Body::empty()).unwrap()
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
