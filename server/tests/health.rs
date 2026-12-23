mod common;

use common::{start_server, test_pool, unreachable_pool};
use serde_json::{Value, json};

async fn get_health(base: &str) -> Value {
    let response = reqwest::get(format!("{base}/health")).await.unwrap();
    assert_eq!(response.status(), 200);
    response.json().await.unwrap()
}

#[tokio::test]
async fn reports_ok_when_db_is_reachable() {
    let base = start_server(test_pool().await).await;

    assert_eq!(
        get_health(&base).await,
        json!({ "server": "ok", "db": "ok" })
    );
}

#[tokio::test]
async fn reports_down_when_db_is_unreachable() {
    let base = start_server(unreachable_pool()).await;

    assert_eq!(
        get_health(&base).await,
        json!({ "server": "ok", "db": "down" })
    );
}
