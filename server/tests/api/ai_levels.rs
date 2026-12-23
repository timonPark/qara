use qara_server::ai::{AiOptions, FakeAi, Level, Method, Provider, Stage};
use reqwest::{Method as Http, Response};
use serde_json::{Value, json};

use crate::account::Account;
use crate::ai_ask::Asking;
use crate::ai_settings::{listed, listing};
use crate::client::assert_refused;
use crate::server::{migrated_pool, start, start_with_ai};

/// 수준을 고른 적이 없는 계정의 답변 수준.
pub fn first_levels() -> Value {
    json!({ "prototype": "default", "prd": "default", "trd": "deep", "design": "default" })
}

/// 이 계정의 화면에 보일 답변 수준.
async fn levels_of(account: &Account) -> Value {
    account.ai_settings().await["levels"].take()
}

#[tokio::test]
async fn a_new_account_goes_deep_only_in_the_trd() {
    let account = Account::new(&start(migrated_pool().await).await).await;

    assert_eq!(levels_of(&account).await, first_levels());
}

/// 답변 수준을 저장한다.
async fn save(account: &Account, levels: Value) -> Response {
    account.send(Http::PUT, "/ai/levels", levels).await
}

#[tokio::test]
async fn saves_only_the_stages_that_were_sent() {
    let account = Account::new(&start(migrated_pool().await).await).await;
    let changes = [
        ("prd", "deep"),
        ("trd", "default"),
        ("design", "deep"),
        ("prototype", "deep"),
        ("prd", "default"),
    ];

    for (stage, level) in changes {
        let mut expected = levels_of(&account).await;
        expected[stage] = json!(level);

        assert_eq!(save(&account, json!({ stage: level })).await.status(), 204);

        assert_eq!(levels_of(&account).await, expected);
    }
}

#[tokio::test]
async fn refuses_a_stage_that_has_no_level() {
    let account = Account::new(&start(migrated_pool().await).await).await;

    for stage in ["problem", "definition"] {
        let response = save(&account, json!({ stage: "deep", "prd": "deep" })).await;
        assert_refused(response, 422, "invalid_request").await;
    }

    assert_eq!(levels_of(&account).await, first_levels());
}

/// 이 계정이 여섯 단계를 차례로 부를 때 연결 부품이 받는 답변 수준.
async fn called_levels(fake: &FakeAi, asking: &Asking) -> Vec<Option<Level>> {
    let before = fake.calls().len();
    for stage in STAGES {
        asking.ask(stage, "질문").await;
    }
    let calls = fake.calls();
    calls[before..].iter().map(|call| call.level).collect()
}

const STAGES: [Stage; 6] = [
    Stage::Problem,
    Stage::Definition,
    Stage::Prototype,
    Stage::Prd,
    Stage::Trd,
    Stage::Design,
];

#[tokio::test]
async fn an_account_that_chose_nothing_is_called_deep_only_in_the_trd() {
    let fake = FakeAi::default();
    let asking = Asking::new(&fake).await;

    let levels = called_levels(&fake, &asking).await;

    let (default, deep) = (Some(Level::Default), Some(Level::Deep));
    assert_eq!(levels, [None, None, default, default, deep, default]);
}

#[tokio::test]
async fn each_stage_is_called_with_the_level_chosen_for_it() {
    let fake = FakeAi::default();
    let asking = Asking::new(&fake).await;
    // 두 번을 합치면 네 단계의 수준이 모두 다르게 바뀌어, 서로 뒤바뀐 단계가 드러난다.
    for [prototype, prd, trd, design] in [
        [Level::Deep, Level::Deep, Level::Default, Level::Default],
        [Level::Deep, Level::Default, Level::Deep, Level::Default],
    ] {
        let levels = json!({ "prototype": prototype, "prd": prd, "trd": trd, "design": design });
        save(&asking.account, levels).await;

        let expected = [prototype, prd, trd, design].map(Some);
        assert_eq!(called_levels(&fake, &asking).await[2..], expected);
    }
}

#[tokio::test]
async fn refuses_an_unknown_level_and_keeps_the_saved_ones() {
    let account = Account::new(&start(migrated_pool().await).await).await;
    save(&account, json!({ "prd": "deep" })).await;
    let before = levels_of(&account).await;

    for level in [json!("deeper"), json!("Deep"), json!(""), Value::Null] {
        let response = save(&account, json!({ "prd": "default", "trd": level })).await;
        assert_refused(response, 422, "invalid_request").await;
    }

    assert_eq!(levels_of(&account).await, before);
}

/// 이 AI 를 고른다.
async fn choose(account: &Account, provider: &str) {
    let body = json!({ "provider": provider });
    let response = account.send(Http::PUT, "/ai/settings", body).await;
    assert_eq!(response.status(), 204);
}

#[tokio::test]
async fn choosing_an_ai_changes_no_level() {
    let lines = [Provider::Claude, Provider::Openai].map(|provider| listed(provider, Method::Api));
    let base = start_with_ai(migrated_pool().await, listing(lines.into())).await;
    let account = Account::new(&base).await;

    choose(&account, "openai").await;
    assert_eq!(levels_of(&account).await, first_levels());

    save(&account, json!({ "prd": "deep", "trd": "default" })).await;
    let chosen = levels_of(&account).await;
    assert_eq!(account.ai_settings().await["provider"], "openai");
    choose(&account, "claude").await;
    assert_eq!(levels_of(&account).await, chosen);
}

#[tokio::test]
async fn the_levels_of_one_account_do_not_reach_another() {
    let fake = FakeAi::default();
    let (asking, other) = (Asking::new(&fake).await, Asking::new(&fake).await);
    save(&other.account, json!({ "design": "deep" })).await;
    let before = called_levels(&fake, &other).await;

    save(
        &asking.account,
        json!({ "prd": "deep", "design": "default" }),
    )
    .await;

    assert_eq!(levels_of(&other.account).await["prd"], "default");
    assert_eq!(called_levels(&fake, &other).await, before);
}

#[tokio::test]
async fn checking_the_connection_uses_no_level() {
    let fake = FakeAi::default();
    let options = AiOptions {
        fake: Some(fake.clone()),
        ..AiOptions::default()
    };
    let base = start_with_ai(migrated_pool().await, options).await;
    let account = Account::new(&base).await;
    let all_deep = json!({ "prototype": "deep", "prd": "deep", "trd": "deep", "design": "deep" });
    save(&account, all_deep).await;

    let answer = account.send(Http::POST, "/ai/check", Value::Null).await;
    answer.text().await.unwrap();

    assert_eq!(fake.calls()[0].level, None);
}
