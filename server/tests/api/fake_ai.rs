use std::time::{Duration, Instant};

use futures_util::StreamExt;
use qara_server::ai::{AiOptions, AnswerPart, FakeAi, Script, Stage};
use reqwest::Method as Http;
use serde_json::{Value, json};
use tokio::time::timeout;

use crate::account::Account;
use crate::ai_ask::{Asking, chunk, chunks, holding, saying};
use crate::ai_connections::{API_KEY, without_adapter};
use crate::server::{migrated_pool, start_with_ai};

/// 맞는 대본이 없을 때의 답.
const SHORT_ANSWER: [&str; 3] = ["가짜 ", "AI의 ", "답입니다."];

#[tokio::test]
async fn records_every_call_without_the_key() {
    let fake = FakeAi::default();
    let asking = Asking::new(&fake).await;

    asking.ask(Stage::Prd, "첫 질문").await;
    asking.ask(Stage::Trd, "둘째 질문").await;

    let call = |stage: &str, level: &str, prompt: &str| {
        json!({
            "provider": "claude", "method": "api", "model": "my-model", "base_url": null,
            "level": level, "stage": stage, "prompt": prompt, "stopped": false,
        })
    };
    let calls = serde_json::to_value(fake.calls()).unwrap();
    assert_eq!(
        calls,
        json!([
            call("prd", "default", "첫 질문"),
            call("trd", "deep", "둘째 질문")
        ])
    );
}

#[tokio::test]
async fn answers_with_the_first_script_whose_conditions_match() {
    let fake = FakeAi::default();
    let asking = Asking::new(&fake).await;
    let for_prd = Script {
        stage: Some(Stage::Prd),
        contains: Some("요약".to_owned()),
        ..saying(&["PRD 요약"])
    };
    let for_trd = Script {
        stage: Some(Stage::Trd),
        ..saying(&["TRD"])
    };
    fake.set_scripts(vec![for_prd, for_trd]);

    let answer = asking.ask(Stage::Prd, "짧게 요약해 줘").await;
    assert_eq!(answer[..1], chunks(&["PRD 요약"]));
    let answer = asking.ask(Stage::Trd, "짧게 요약해 줘").await;
    assert_eq!(answer[..1], chunks(&["TRD"]));
    let answer = asking.ask(Stage::Prd, "다른 말").await;
    assert_eq!(answer[..3], SHORT_ANSWER.map(chunk));
}

#[tokio::test]
async fn gives_a_short_answer_when_there_is_no_script() {
    let asking = Asking::new(&FakeAi::default()).await;

    let answer = asking.ask(Stage::Prd, "질문").await;

    assert_eq!(answer[..3], SHORT_ANSWER.map(chunk));
    assert_eq!(answer[3..], [AnswerPart::Done]);
}

#[tokio::test]
async fn waits_as_long_as_the_script_says() {
    let fake = FakeAi::default();
    let asking = Asking::new(&fake).await;
    fake.set_scripts(vec![Script {
        first_delay_ms: 200,
        interval_ms: 100,
        ..saying(&["하나", "둘"])
    }]);
    let mut answer = asking.start(Stage::Prd, "질문").await;
    let started = Instant::now();

    assert_eq!(answer.next().await, Some(chunk("하나")));
    assert!(started.elapsed() >= Duration::from_millis(200));
    assert_eq!(answer.next().await, Some(chunk("둘")));
    assert!(started.elapsed() >= Duration::from_millis(300));
    assert_eq!(answer.next().await, Some(AnswerPart::Done));
    assert!(started.elapsed() >= Duration::from_millis(400));
}

#[tokio::test]
async fn holds_the_end_until_it_is_released() {
    let fake = FakeAi::default();
    let asking = Asking::new(&fake).await;
    let release: [fn(&FakeAi); 2] = [FakeAi::release, |fake| fake.set_scripts(vec![])];
    for release in release {
        fake.set_scripts(vec![holding(&["하나"])]);
        let mut answer = asking.start(Stage::Prd, "질문").await;
        assert_eq!(answer.next().await, Some(chunk("하나")));
        let waited = timeout(Duration::from_millis(100), answer.next()).await;
        assert!(waited.is_err());

        release(&fake);

        assert_eq!(answer.next().await, Some(AnswerPart::Done));
    }
}

#[tokio::test]
async fn records_that_the_reader_stopped_before_the_end() {
    let fake = FakeAi::default();
    let asking = Asking::new(&fake).await;
    fake.set_scripts(vec![holding(&["하나"])]);
    let mut answer = asking.start(Stage::Prd, "질문").await;
    answer.next().await;
    assert!(!fake.calls()[0].stopped);

    drop(answer);

    assert!(fake.calls()[0].stopped);
}

/// 이 가짜 AI 로 켠 서버의, 키를 저장한 계정. 가짜 AI 가 없으면 연결 부품도 없는 서버다.
async fn account_on_server(fake: Option<FakeAi>) -> Account {
    let options = AiOptions {
        fake,
        ..without_adapter()
    };
    let base = start_with_ai(migrated_pool().await, options).await;
    let account = Account::new(&base).await;
    let body = json!({ "method": "api", "api_key": API_KEY });
    account.save_claude(body).await;
    account
}

#[tokio::test]
async fn takes_scripts_and_gives_records_over_http() {
    let account = account_on_server(Some(FakeAi::default())).await;
    let script = json!([{ "chunks": ["하나"], "hold": true, "failure": { "kind": "truncated" } }]);
    let response = account.send(Http::PUT, "/test/ai/scripts", script).await;
    assert_eq!(response.status(), 204);

    let mut answer = account.send(Http::POST, "/ai/check", Value::Null).await;
    assert!(answer.chunk().await.unwrap().is_some());
    let release = account.send(Http::POST, "/test/ai/scripts/release", Value::Null);
    assert_eq!(release.await.status(), 204);

    let rest = answer.text().await.unwrap();
    assert!(rest.contains(r#"{"kind":"truncated","#), "{rest}");
    let calls = account.send(Http::GET, "/test/ai/calls", Value::Null).await;
    assert_eq!(calls.json::<Vec<Value>>().await.unwrap().len(), 1);
}

#[tokio::test]
async fn a_server_without_the_fake_has_no_test_paths_and_calls_nobody() {
    let account = account_on_server(None).await;
    for (http, path) in [
        (Http::PUT, "/test/ai/scripts"),
        (Http::POST, "/test/ai/scripts/release"),
        (Http::GET, "/test/ai/calls"),
    ] {
        assert_eq!(account.send(http, path, json!([])).await.status(), 404);
    }
    let answer = account.send(Http::POST, "/ai/check", Value::Null).await;
    let text = answer.text().await.unwrap();
    assert!(
        text.contains(r#"{"kind":"other","detail":"adapter_missing"}"#),
        "{text}"
    );
}
