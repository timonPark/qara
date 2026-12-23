use std::net::Ipv4Addr;

use qara_server::{MIGRATOR, connect_pool, router};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::net::TcpListener;

/// 비어 있는 포트로 서버를 띄우고 주소를 돌려준다.
async fn start_server(pool: PgPool) -> String {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router(pool)).await.unwrap() });
    format!("http://{address}")
}

async fn get_health(base: &str) -> Value {
    let response = reqwest::get(format!("{base}/health")).await.unwrap();
    assert_eq!(response.status(), 200);
    response.json().await.unwrap()
}

#[tokio::test]
async fn reports_ok_when_db_is_reachable() {
    dotenvy::dotenv().ok();
    let url = std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL 이 없다");
    let pool = connect_pool(&url).unwrap();
    MIGRATOR.run(&pool).await.unwrap();

    let base = start_server(pool).await;

    assert_eq!(
        get_health(&base).await,
        json!({ "server": "ok", "db": "ok" })
    );
}

#[tokio::test]
async fn reports_down_when_db_is_unreachable() {
    // 1번 포트에는 아무것도 없다.
    let pool = connect_pool("postgres://qara:qara@127.0.0.1:1/qara").unwrap();

    let base = start_server(pool).await;

    assert_eq!(
        get_health(&base).await,
        json!({ "server": "ok", "db": "down" })
    );
}
