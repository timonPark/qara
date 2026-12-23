use serde_json::{Value, json};

use crate::server::{migrated_pool, start, unreachable_pool};

/// `GET /health` 의 답.
async fn get_health(base: &str) -> Value {
    let response = reqwest::get(format!("{base}/health")).await.unwrap();
    assert_eq!(response.status(), 200);
    response.json().await.unwrap()
}

#[tokio::test]
async fn reports_ok_when_db_is_reachable() {
    let base = start(migrated_pool().await).await;

    let health = get_health(&base).await;

    assert_eq!(health, json!({ "server": "ok", "db": "ok" }));
}

#[tokio::test]
async fn reports_down_when_db_is_unreachable() {
    let base = start(unreachable_pool()).await;

    let health = get_health(&base).await;

    assert_eq!(health, json!({ "server": "ok", "db": "down" }));
}
