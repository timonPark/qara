use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use qara_server::ai::{AiOptions, ConnectionList, Method, Provider, SecretKey};
use reqwest::Method as Http;
use serde_json::json;
use sqlx::PgPool;

use crate::account::Account;
use crate::ai_settings::listed;
use crate::client::assert_refused;
use crate::server::{migrated_pool, start_with_ai};

pub const API_KEY: &str = "sk-ant-api03-test-0123456789";

/// 이 계정이 저장한 Claude 연결의 연결 방식, API 키 칸, 모델 이름.
type Row = (String, Option<String>, Option<String>);

/// DB 에 저장된 이 계정의 Claude 연결.
async fn saved_row(pool: &PgPool, account: &Account) -> Row {
    let query = "SELECT method, ai_connections.api_key, model
                 FROM ai_connections JOIN accounts ON accounts.id = account_id
                 WHERE email = $1 AND provider = 'claude'";
    let row = sqlx::query_as(query).bind(&account.email).fetch_one(pool);
    row.await.unwrap()
}

/// API 키를 저장할 수 있는 서버의 설정. 비밀 키는 이 글자 32개다.
pub fn with_secret_key(letter: u8) -> AiOptions {
    let secret_key = SecretKey::parse(&BASE64_STANDARD.encode([letter; 32]));
    AiOptions {
        secret_key: Some(secret_key.unwrap()),
        ..AiOptions::default()
    }
}

/// 연결 부품이 비어 있는 서버의 설정. 기본 연결 목록에 부품이 생겨도 실제 AI 를 부르지 않는다.
pub fn without_adapter() -> AiOptions {
    let line = listed(Provider::Claude, Method::Api);
    AiOptions {
        connections: ConnectionList::new(vec![line]),
        ..with_secret_key(b'a')
    }
}

/// Claude 를 API 와 구독으로 연결할 수 있는 서버의 설정.
fn with_subscription() -> AiOptions {
    let methods = [Method::Api, Method::Subscription];
    let lines = methods.map(|method| listed(Provider::Claude, method));
    AiOptions {
        connections: ConnectionList::new(lines.into()),
        ..with_secret_key(b'a')
    }
}

/// 새 서버와 새 계정.
async fn new_account(pool: &PgPool) -> Account {
    let base = start_with_ai(pool.clone(), with_secret_key(b'a')).await;
    Account::new(&base).await
}

#[tokio::test]
async fn stores_the_api_key_encrypted_and_never_returns_it() {
    let pool = migrated_pool().await;
    let account = new_account(&pool).await;

    let body = json!({ "method": "api", "api_key": format!(" {API_KEY}\n") });
    let response = account.save_claude(body).await;

    assert_eq!(response.status(), 204);
    let (method, stored, _) = saved_row(&pool, &account).await;
    assert_eq!(method, "api");
    let stored = stored.unwrap();
    assert!(!stored.contains(API_KEY) && !stored.contains("sk-ant"));
    let connections = json!([{
        "provider": "claude", "method": "api", "has_api_key": true,
        "model": null, "base_url": null,
    }]);
    assert_eq!(account.ai_settings().await["connections"], connections);
}

#[tokio::test]
async fn saves_the_model_alone_and_keeps_the_stored_key() {
    let pool = migrated_pool().await;
    let account = new_account(&pool).await;
    let model_only = json!({ "method": "api", "model": " my-model " });
    assert_eq!(account.save_claude(model_only.clone()).await.status(), 204);
    let (_, no_key, model) = saved_row(&pool, &account).await;
    assert_eq!((no_key, model.as_deref()), (None, Some("my-model")));
    let with_key = json!({ "method": "api", "api_key": API_KEY });
    assert_eq!(account.save_claude(with_key).await.status(), 204);
    let before = saved_row(&pool, &account).await;
    assert_eq!(before.2.as_deref(), Some("my-model"));

    let cleared = json!({ "method": "api", "model": " " });
    assert_eq!(account.save_claude(cleared).await.status(), 204);

    let (_, key, model) = saved_row(&pool, &account).await;
    assert!(key.is_some());
    assert_eq!((key, model), (before.1, None));
}

#[tokio::test]
async fn refuses_an_api_key_that_cannot_be_one() {
    let pool = migrated_pool().await;
    let account = new_account(&pool).await;
    let longest = json!({ "method": "api", "api_key": "k".repeat(300) });
    assert_eq!(account.save_claude(longest).await.status(), 204);
    let before = saved_row(&pool, &account).await;

    for api_key in ["", " \n ", "sk-한글", "sk-a\nb", &"k".repeat(301)] {
        let body = json!({ "method": "api", "api_key": api_key, "model": "changed" });
        assert_refused(account.save_claude(body).await, 422, "invalid_api_key").await;
    }

    assert_eq!(saved_row(&pool, &account).await, before);
}

#[tokio::test]
async fn refuses_a_model_name_over_100_letters() {
    let pool = migrated_pool().await;
    let account = new_account(&pool).await;
    let longest = "모".repeat(100);
    let body = json!({ "method": "api", "model": longest });
    assert_eq!(account.save_claude(body).await.status(), 204);

    let body = json!({ "method": "api", "model": "모".repeat(101) });
    assert_refused(account.save_claude(body).await, 422, "model_too_long").await;

    let (_, _, model) = saved_row(&pool, &account).await;
    assert_eq!(model, Some(longest));
}

#[tokio::test]
async fn refuses_a_connection_that_is_not_listed_and_keeps_the_stored_key() {
    let pool = migrated_pool().await;
    let account = new_account(&pool).await;
    let body = json!({ "method": "api", "api_key": API_KEY });
    account.save_claude(body).await;
    let before = saved_row(&pool, &account).await;

    for (provider, method) in [("claude", "local"), ("openai", "api")] {
        let path = format!("/ai/connections/{provider}");
        let response = account.send(Http::PUT, &path, json!({ "method": method }));
        assert_refused(response.await, 422, "connection_not_listed").await;
    }

    assert_eq!(saved_row(&pool, &account).await, before);
}

#[tokio::test]
async fn changing_the_method_keeps_the_key_and_the_model() {
    let pool = migrated_pool().await;
    let base = start_with_ai(pool.clone(), with_subscription()).await;
    let account = Account::new(&base).await;
    let body = json!({ "method": "api", "api_key": API_KEY, "model": "my-model" });
    account.save_claude(body).await;
    let (_, key, model) = saved_row(&pool, &account).await;

    let response = account
        .save_claude(json!({ "method": "subscription" }))
        .await;

    assert_eq!(response.status(), 204);
    let expected = ("subscription".to_owned(), key, model);
    assert_eq!(saved_row(&pool, &account).await, expected);
}

#[tokio::test]
async fn deleting_the_key_leaves_the_rest() {
    let pool = migrated_pool().await;
    let account = new_account(&pool).await;
    let other = new_account(&pool).await;
    let body = json!({ "method": "api", "api_key": API_KEY, "model": "my-model" });
    account.save_claude(body.clone()).await;
    other.save_claude(body).await;

    let response = account.delete_claude_key().await;

    assert_eq!(response.status(), 204);
    let expected = ("api".to_owned(), None, Some("my-model".to_owned()));
    assert_eq!(saved_row(&pool, &account).await, expected);
    let settings = account.ai_settings().await;
    assert_eq!(settings["connections"][0]["has_api_key"], false);
    assert!(saved_row(&pool, &other).await.1.is_some());
}

#[tokio::test]
async fn stores_nothing_when_there_is_no_secret_key() {
    let pool = migrated_pool().await;
    let base = start_with_ai(pool.clone(), AiOptions::default()).await;
    let account = Account::new(&base).await;

    let body = json!({ "method": "api", "api_key": API_KEY, "model": "my-model" });
    let response = account.save_claude(body).await;

    assert_refused(response, 503, "secret_key_not_configured").await;
    assert_eq!(account.ai_settings().await["connections"], json!([]));
}

#[tokio::test]
async fn the_same_key_is_stored_differently_each_time() {
    let pool = migrated_pool().await;
    let account = new_account(&pool).await;
    let body = json!({ "method": "api", "api_key": API_KEY });
    account.save_claude(body.clone()).await;
    let first = saved_row(&pool, &account).await;

    account.save_claude(body).await;

    assert_ne!(saved_row(&pool, &account).await.1, first.1);
}

#[tokio::test]
async fn another_account_does_not_see_the_connection() {
    let account = new_account(&migrated_pool().await).await;
    let body = json!({ "method": "api", "api_key": API_KEY, "model": "my-model" });
    account.save_claude(body).await;

    let other = new_account(&migrated_pool().await).await;

    assert_eq!(other.ai_settings().await["connections"], json!([]));
}

#[tokio::test]
async fn refuses_everyone_who_is_not_logged_in() {
    let base = start_with_ai(migrated_pool().await, with_secret_key(b'a')).await;
    let stranger = Account::logged_out(&base);
    let connection = json!({ "method": "api" });
    for (http, path, body) in [
        (Http::GET, "/ai/settings", json!(null)),
        (Http::PUT, "/ai/settings", json!({ "provider": "claude" })),
        (Http::PUT, "/ai/connections/claude", connection),
        (Http::DELETE, "/ai/connections/claude/api-key", json!(null)),
        (Http::POST, "/ai/check", json!(null)),
        (Http::PUT, "/ai/levels", json!({ "prd": "deep" })),
    ] {
        let response = stranger.send(http, path, body).await;
        assert_refused(response, 401, "not_logged_in").await;
    }
}
