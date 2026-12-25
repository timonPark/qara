use reqwest::Method as Http;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::account::Account;
use crate::client::assert_refused;
use crate::server::{migrated_pool, start};

/// 이 계정이 저장한 로컬 모델 연결의 연결 방식, 서버 주소, 모델 이름, API 키 칸.
type Row = (String, Option<String>, Option<String>, Option<String>);

/// DB 에 저장된 이 계정의 로컬 모델 연결들.
async fn saved_rows(pool: &PgPool, account: &Account) -> Vec<Row> {
    let query = "SELECT method, base_url, model, ai_connections.api_key
                 FROM ai_connections JOIN accounts ON accounts.id = account_id
                 WHERE email = $1 AND provider = 'local'";
    let rows = sqlx::query_as(query).bind(&account.email).fetch_all(pool);
    rows.await.unwrap()
}

/// 새 서버와 새 계정.
async fn new_account(pool: &PgPool) -> Account {
    Account::new(&start(pool.clone()).await).await
}

/// 로컬 모델로 연결하는 값.
fn local(base_url: &str, model: &str) -> Value {
    json!({ "method": "local", "base_url": base_url, "model": model })
}

#[tokio::test]
async fn saves_the_address_and_the_model_without_the_blanks_around_them() {
    let pool = migrated_pool().await;
    let account = new_account(&pool).await;

    let body = local(" http://127.0.0.1:11434/ \n", " gemma4 ");
    let response = account.save_local(body).await;

    assert_eq!(response.status(), 204);
    let address = "http://127.0.0.1:11434/";
    let row = ("local", Some(address), Some("gemma4"), None::<&str>);
    let owned = |text: &str| text.to_owned();
    let row = (owned(row.0), row.1.map(owned), row.2.map(owned), None);
    assert_eq!(saved_rows(&pool, &account).await, [row]);
    let connections = json!([{
        "provider": "local", "method": "local", "has_api_key": false,
        "model": "gemma4", "base_url": address,
    }]);
    assert_eq!(account.ai_settings().await["connections"], connections);
}

#[tokio::test]
async fn refuses_an_address_that_cannot_be_one() {
    let pool = migrated_pool().await;
    let account = new_account(&pool).await;
    let not_addresses = [
        "",
        " \n ",
        "localhost:11434",
        "ftp://127.0.0.1",
        "http://",
        "http://a b",
    ];
    for address in not_addresses {
        let response = account.save_local(local(address, "gemma4")).await;
        assert_refused(response, 422, "invalid_base_url").await;
    }
    let response = account.save_local(json!({ "method": "local", "model": "gemma4" }));
    assert_refused(response.await, 422, "invalid_base_url").await;

    assert_eq!(saved_rows(&pool, &account).await, []);
}

#[tokio::test]
async fn refuses_an_address_over_255_letters() {
    let pool = migrated_pool().await;
    let account = new_account(&pool).await;
    let of_length = |length: usize| format!("http://{}", "a/".repeat(length))[..length].to_owned();
    let longest = of_length(255);
    let response = account.save_local(local(&longest, "gemma4")).await;
    assert_eq!(response.status(), 204);

    let response = account.save_local(local(&of_length(256), "gemma4")).await;

    assert_refused(response, 422, "base_url_too_long").await;
    assert_eq!(saved_rows(&pool, &account).await[0].1, Some(longest));
}

#[tokio::test]
async fn refuses_to_save_without_a_model_name() {
    let pool = migrated_pool().await;
    let account = new_account(&pool).await;
    let address = "http://127.0.0.1:11434";
    let no_model = json!({ "method": "local", "base_url": address });

    for body in [no_model, local(address, ""), local(address, " \n ")] {
        let response = account.save_local(body).await;
        assert_refused(response, 422, "model_required").await;
    }

    assert_eq!(saved_rows(&pool, &account).await, []);
}

#[tokio::test]
async fn refuses_an_api_key() {
    let pool = migrated_pool().await;
    let account = new_account(&pool).await;
    let body = json!({
        "method": "local", "base_url": "http://127.0.0.1:11434",
        "model": "gemma4", "api_key": "sk-test",
    });

    let response = account.save_local(body).await;

    assert_refused(response, 422, "invalid_request").await;
    assert_eq!(saved_rows(&pool, &account).await, []);
}

#[tokio::test]
async fn refuses_a_model_name_over_100_letters() {
    let pool = migrated_pool().await;
    let account = new_account(&pool).await;
    let body = local("http://127.0.0.1:11434", &"모".repeat(101));

    let response = account.save_local(body).await;

    assert_refused(response, 422, "model_too_long").await;
    assert_eq!(saved_rows(&pool, &account).await, []);
}

#[tokio::test]
async fn keeps_the_address_and_the_model_while_another_ai_is_chosen() {
    let pool = migrated_pool().await;
    let account = new_account(&pool).await;
    let response = account.save_local(local("http://127.0.0.1:11434", "gemma4"));
    assert_eq!(response.await.status(), 204);
    let before = saved_rows(&pool, &account).await;

    for provider in ["local", "claude", "local"] {
        let body = json!({ "provider": provider });
        let response = account.send(Http::PUT, "/ai/settings", body).await;
        assert_eq!(response.status(), 204);
    }
    account.save_claude(json!({ "method": "api", "model": "other" })).await;

    assert_eq!(saved_rows(&pool, &account).await, before);
}
