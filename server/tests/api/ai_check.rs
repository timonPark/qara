use std::time::Duration;

use axum::body::to_bytes;
use futures_util::stream;
use qara_server::ai::{AiOptions, FailureDetail, FailureKind, FakeAi, Method};
use qara_server::notices::{Notice, Progress, TaskFailure, respond};
use reqwest::{Method as Http, Response};
use serde_json::{Value, json};
use tokio::time::{sleep, timeout};

use crate::account::Account;
use crate::ai_ask::{failing, holding, saying};
use crate::ai_connections::{API_KEY, with_secret_key};
use crate::server::{migrated_pool, start_with_ai};

/// 이 가짜 AI 를 쓰는 서버의 새 계정.
async fn new_account(fake: &FakeAi) -> Account {
    let options = AiOptions {
        fake: Some(fake.clone()),
        ..with_secret_key(b'a')
    };
    let base = start_with_ai(migrated_pool().await, options).await;
    Account::new(&base).await
}

/// 연결 확인을 부른다.
async fn check(account: &Account) -> Response {
    let response = account.send(Http::POST, "/ai/check", Value::Null).await;
    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["content-type"], "text/event-stream");
    response
}

/// 알림 하나가 흘러오는 모양.
fn notice(name: &str, data: &str) -> String {
    format!("event: {name}\ndata: {data}\n\n")
}

/// 이 가짜 AI 를 쓰는 서버의, 키와 모델 이름을 저장한 계정.
async fn account_with_key(fake: &FakeAi) -> Account {
    let account = new_account(fake).await;
    let body = json!({ "method": "api", "api_key": API_KEY, "model": "my-model" });
    account.save_claude(body).await;
    account
}

#[tokio::test]
async fn streams_the_answer() {
    let fake = FakeAi::default();
    fake.set_scripts(vec![saying(&["하나\n", "둘"])]);
    let account = account_with_key(&fake).await;

    let text = check(&account).await.text().await.unwrap();

    let expected = [
        notice("chunk", r#"{"text":"하나\n"}"#),
        notice("chunk", r#"{"text":"둘"}"#),
        notice("done", "{}"),
    ];
    assert_eq!(text, expected.concat());
}

#[tokio::test]
async fn calls_once_and_only_when_checking() {
    let fake = FakeAi::default();
    let account = account_with_key(&fake).await;
    account.ai_settings().await;
    assert!(fake.calls().is_empty());

    check(&account).await.text().await.unwrap();

    let calls = fake.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!((calls[0].stage, calls[0].level), (None, None));
    assert_eq!(calls[0].model.as_deref(), Some("my-model"));
}

#[tokio::test]
async fn ends_with_the_failure() {
    let fake = FakeAi::default();
    let account = account_with_key(&fake).await;
    let limited = r#"{"kind":"rate_limited","detail":null}"#;
    let timeout = r#"{"kind":"other","detail":"timeout"}"#;
    for (failure, data) in [
        (FailureKind::RateLimited.into(), limited),
        (FailureDetail::Timeout.into(), timeout),
    ] {
        fake.set_scripts(vec![failing(&[], failure)]);
        let text = check(&account).await.text().await.unwrap();
        assert_eq!(text, notice("failed", data));
    }
}

#[tokio::test]
async fn an_account_that_saved_nothing_is_called_by_subscription() {
    let fake = FakeAi::default();
    let account = new_account(&fake).await;

    check(&account).await.text().await.unwrap();

    let methods: Vec<Method> = fake.calls().iter().map(|call| call.method).collect();
    assert_eq!(methods, [Method::Subscription]);
}

#[tokio::test]
async fn an_api_connection_saved_without_a_key_calls_nobody() {
    let fake = FakeAi::default();
    let account = new_account(&fake).await;
    account.save_claude(json!({ "method": "api" })).await;

    let text = check(&account).await.text().await.unwrap();

    let no_key = r#"{"kind":"not_configured","detail":"no_api_key"}"#;
    assert_eq!(text, notice("failed", no_key));
    assert!(fake.calls().is_empty());
}

#[tokio::test]
async fn tells_the_step_and_the_counts_when_they_are_known() {
    let progress = |done, total| {
        let step = "그리기".to_owned();
        Notice::Progress(Progress { step, done, total })
    };
    let notices = [progress(Some(1), Some(3)), progress(None, None)];
    let body = respond(stream::iter(notices)).into_body();
    let bytes = to_bytes(body, usize::MAX).await.unwrap();

    let expected = [
        notice("progress", r#"{"step":"그리기","done":1,"total":3}"#),
        notice("progress", r#"{"step":"그리기"}"#),
    ];
    assert_eq!(
        String::from_utf8(bytes.to_vec()).unwrap(),
        expected.concat()
    );
}

#[tokio::test]
async fn a_task_can_end_with_its_own_kind_of_failure() {
    let kind = "bad_format";
    let failure = Notice::Failed(TaskFailure::Own { kind, detail: None });

    let body = respond(stream::iter([failure])).into_body();

    let bytes = to_bytes(body, usize::MAX).await.unwrap();
    let expected = notice("failed", r#"{"kind":"bad_format","detail":null}"#);
    assert_eq!(bytes, expected);
}

#[tokio::test]
async fn stops_the_call_when_the_reader_hangs_up() {
    let fake = FakeAi::default();
    let account = account_with_key(&fake).await;
    fake.set_scripts(vec![holding(&["하나"])]);
    let mut response = check(&account).await;
    assert!(response.chunk().await.unwrap().is_some());
    assert!(!fake.calls()[0].stopped);

    drop(response);

    let stopped = async {
        while !fake.calls()[0].stopped {
            sleep(Duration::from_millis(10)).await;
        }
    };
    timeout(Duration::from_secs(5), stopped).await.unwrap();
}
