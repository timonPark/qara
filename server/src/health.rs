use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use sqlx::PgPool;

#[derive(Serialize)]
struct Health {
    server: &'static str,
    db: &'static str,
}

pub fn routes() -> Router<PgPool> {
    Router::new().route("/health", get(health))
}

async fn health(State(pool): State<PgPool>) -> Json<Health> {
    let db = match sqlx::query("SELECT 1").execute(&pool).await {
        Ok(_) => "ok",
        Err(error) => {
            eprintln!("DB 에 연결하지 못했다: {error}");
            "down"
        }
    };
    Json(Health { server: "ok", db })
}
