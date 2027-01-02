use qara_server::ai::{AiOptions, Failure, FailureKind, FakeAi, Script};
use reqwest::{Method as Http, Response};
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Transaction};

use crate::account::Account;
use crate::client::assert_refused;
use crate::server::{migrated_pool, start, start_with_ai};

/// 단계 종류. 순서대로다.
pub const KINDS: [&str; 6] = ["problem", "definition", "prototype", "prd", "trd", "design"];

/// 인스턴스를 만들어 달라고 한다.
async fn ask_to_create(account: &Account, name: &str, first_message: &str) -> Response {
    let body = json!({ "name": name, "first_message": first_message });
    account.send(Http::POST, "/instances", body).await
}

/// 인스턴스를 만들고 답을 돌려준다.
pub async fn create(account: &Account, name: &str) -> Value {
    let response = ask_to_create(account, name, "불편한 점").await;
    assert_eq!(response.status(), 201);
    response.json().await.unwrap()
}

/// 이 인스턴스의 단계들. 만든 순서대로 종류와, 나머지 칸이 처음 값인지.
async fn saved_stages(pool: &PgPool, id: i64) -> Vec<(String, bool)> {
    let select = "SELECT kind, confirmed_at IS NULL AND recheck_reason IS NULL
                      AND skipped_at IS NULL AND NOT needs_recheck
                  FROM stages WHERE instance_id = $1 ORDER BY id";
    let select = sqlx::query_as(select).bind(id);
    select.fetch_all(pool).await.unwrap()
}

/// 칸이 모두 처음 값인 단계.
fn untouched(kind: &str) -> (String, bool) {
    (kind.to_owned(), true)
}

/// 이 인스턴스에 남은 말들. 단계 종류, 말한 쪽, 내용.
async fn saved_messages(pool: &PgPool, id: i64) -> Vec<(String, String, String)> {
    let select = "SELECT kind, speaker, body
                  FROM messages JOIN stages ON stages.id = stage_id WHERE instance_id = $1";
    let select = sqlx::query_as(select).bind(id);
    select.fetch_all(pool).await.unwrap()
}

/// 이 계정의 인스턴스들의 이름.
async fn saved_names(pool: &PgPool, account: &Account) -> Vec<String> {
    let select = "SELECT name FROM instances JOIN accounts ON accounts.id = account_id
                  WHERE email = $1";
    let select = sqlx::query_scalar(select).bind(&account.email);
    select.fetch_all(pool).await.unwrap()
}

/// 이 말 하나만 문제인식 단계의 사람의 말로 남았다.
async fn assert_only_said(pool: &PgPool, id: i64, body: &str) {
    let said = ["problem", "person", body].map(str::to_owned);
    assert_eq!(saved_messages(pool, id).await, [said.into()]);
}

/// 늘 AI 가 연결돼 있지 않다고 실패하는 가짜 AI.
fn unconfigured_ai() -> FakeAi {
    let fake = FakeAi::default();
    fake.set_scripts(vec![Script {
        failure: Some(Failure::from(FailureKind::NotConfigured)),
        ..Script::default()
    }]);
    fake
}

/// 이 가짜 AI 를 쓰는 서버의 설정.
fn using(fake: &FakeAi) -> AiOptions {
    AiOptions {
        fake: Some(fake.clone()),
        ..AiOptions::default()
    }
}

#[tokio::test]
async fn creates_an_instance_with_six_stages_and_the_first_message_without_calling_the_ai() {
    let pool = migrated_pool().await;
    let fake = unconfigured_ai();
    let base = start_with_ai(pool.clone(), using(&fake)).await;
    let account = Account::new(&base).await;

    let response = ask_to_create(&account, "  독서 모임 ", " \n모임 날짜를\n못 정해요\n ").await;

    assert_eq!(response.status(), 201);
    let created: Value = response.json().await.unwrap();
    assert_eq!(created["name"], "독서 모임");
    assert!(created["created_at"].is_string());
    assert_eq!(created.as_object().unwrap().len(), 3);
    let id = created["id"].as_i64().unwrap();
    assert_eq!(saved_names(&pool, &account).await, ["독서 모임"]);
    assert_eq!(saved_stages(&pool, id).await, KINDS.map(untouched));
    assert_only_said(&pool, id, "모임 날짜를\n못 정해요").await;
    assert!(fake.calls().is_empty());
}

#[tokio::test]
async fn refuses_a_missing_or_long_name_and_a_missing_first_message() {
    let pool = migrated_pool().await;
    let account = Account::new(&start(pool.clone()).await).await;
    let too_long = "가".repeat(101);
    for (name, first_message, reason) in [
        ("", "불편해요", "name_missing"),
        (" \n\t ", "불편해요", "name_missing"),
        (&too_long, "불편해요", "name_too_long"),
        ("독서 모임", "", "first_message_missing"),
        ("독서 모임", " \n ", "first_message_missing"),
    ] {
        let response = ask_to_create(&account, name, first_message).await;

        assert_refused(response, 422, reason).await;
    }
    assert!(saved_names(&pool, &account).await.is_empty());
}

#[tokio::test]
async fn takes_a_name_of_100_letters_and_a_first_message_of_any_length() {
    let pool = migrated_pool().await;
    let account = Account::new(&start(pool.clone()).await).await;
    let longest = "가".repeat(100);
    let first_message = "불편".repeat(1_000_000);

    let response = ask_to_create(&account, &format!(" {longest} "), &first_message).await;

    assert_eq!(response.status(), 201);
    let id = response.json::<Value>().await.unwrap()["id"].as_i64();
    assert_eq!(saved_names(&pool, &account).await, [longest]);
    assert!(saved_messages(&pool, id.unwrap()).await[0].2 == first_message);
}

/// 막 만든 인스턴스가 목록에 나오는 모양.
fn new_line(created: &Value) -> Value {
    json!({
        "id": created["id"], "name": created["name"], "created_at": created["created_at"],
        "current": { "kind": "problem", "state": "in_progress" },
    })
}

/// `GET /instances` 의 답.
pub async fn list(account: &Account) -> Value {
    let response = account.send(Http::GET, "/instances", Value::Null).await;
    assert_eq!(response.status(), 200);
    response.json().await.unwrap()
}

#[tokio::test]
async fn lists_only_my_instances_from_the_newest_with_the_current_stage() {
    let base = start(migrated_pool().await).await;
    let (account, other) = (Account::new(&base).await, Account::new(&base).await);
    let older = create(&account, "같은 이름").await;
    let newer = create(&account, "같은 이름").await;

    let listed = list(&account).await;

    assert_eq!(listed, json!([new_line(&newer), new_line(&older)]));
    assert_eq!(list(&other).await, json!([]));
}

/// `GET /instances/{id}` 를 부른다.
pub async fn open(account: &Account, id: &str) -> Response {
    let path = format!("/instances/{id}");
    account.send(Http::GET, &path, Value::Null).await
}

/// 막 만든 인스턴스의 단계 하나.
fn new_stage(kind: &str) -> Value {
    let state = if kind == "problem" {
        "in_progress"
    } else {
        "waiting"
    };
    json!({
        "kind": kind, "state": state, "confirmed_at": null,
        "needs_recheck": false, "recheck_reason": null, "making": false,
    })
}

#[tokio::test]
async fn opens_my_instance_with_its_six_stages_in_order() {
    let base = start(migrated_pool().await).await;
    let account = Account::new(&base).await;
    let created = create(&account, "독서 모임").await;

    let response = open(&account, &created["id"].to_string()).await;

    assert_eq!(response.status(), 200);
    let mut expected = new_line(&created);
    expected["stages"] = json!(KINDS.map(new_stage));
    assert_eq!(response.json::<Value>().await.unwrap(), expected);
}

#[tokio::test]
async fn answers_the_same_404_for_others_instances_unknown_ids_and_ids_that_are_not_numbers() {
    let base = start(migrated_pool().await).await;
    let others = create(&Account::new(&base).await, "남의 것").await["id"].to_string();
    let account = Account::new(&base).await;

    for id in [
        &others,
        "0",
        "-1",
        "9223372036854775807",
        "99999999999999999999",
        "abc",
        "1.5",
    ] {
        assert_refused(open(&account, id).await, 404, "not_found").await;
    }
}

#[tokio::test]
async fn refuses_every_path_without_a_login() {
    let base = start(migrated_pool().await).await;
    let id = create(&Account::new(&base).await, "남의 것").await["id"].to_string();
    let visitor = Account::logged_out(&base);

    let created = ask_to_create(&visitor, "이름", "불편해요").await;
    assert_refused(created, 401, "not_logged_in").await;
    let listed = visitor.send(Http::GET, "/instances", Value::Null).await;
    assert_refused(listed, 401, "not_logged_in").await;
    for id in [&id, "0", "abc"] {
        assert_refused(open(&visitor, id).await, 401, "not_logged_in").await;
    }
}

#[tokio::test]
async fn leaves_nothing_when_the_first_message_cannot_be_saved() {
    let pool = migrated_pool().await;
    let account = Account::new(&start(pool.clone()).await).await;

    // PostgreSQL 의 글자 칸은 NUL 을 받지 않아, 인스턴스와 단계를 만든 뒤에 막힌다.
    let response = ask_to_create(&account, "독서 모임", "불편\0해요").await;

    assert!(!response.status().is_success());
    assert!(saved_names(&pool, &account).await.is_empty());
}

/// 이 인스턴스를 만든 시각을 하루 앞당긴다.
async fn make_older(pool: &PgPool, created: &Value) {
    let update = "UPDATE instances SET created_at = created_at - interval '1 day' WHERE id = $1";
    let update = sqlx::query(update).bind(created["id"].as_i64());
    update.execute(pool).await.unwrap();
}

#[tokio::test]
async fn lists_by_the_time_of_creation_not_by_the_number() {
    let pool = migrated_pool().await;
    let account = Account::new(&start(pool.clone()).await).await;
    let newer = create(&account, "나중").await;
    let older = create(&account, "먼저").await;
    make_older(&pool, &older).await;

    let listed = list(&account).await;

    let ids = [&listed[0]["id"], &listed[1]["id"]];
    assert_eq!(ids, [&newer["id"], &older["id"]]);
}

/// 이 인스턴스의 문제정의 단계에 말을 남긴다.
async fn say(transaction: &mut Transaction<'_, Postgres>, id: Option<i64>, body: &str) {
    let insert = "INSERT INTO messages (stage_id, speaker, body)
                  SELECT id, 'person', $2 FROM stages WHERE instance_id = $1 AND kind = 'definition'";
    let insert = sqlx::query(insert).bind(id).bind(body);
    insert.execute(&mut **transaction).await.unwrap();
}

#[tokio::test]
async fn messages_left_together_keep_the_order_of_their_times() {
    let pool = migrated_pool().await;
    let account = Account::new(&start(pool.clone()).await).await;
    let id = create(&account, "독서 모임").await["id"].as_i64();

    let mut together = pool.begin().await.unwrap();
    say(&mut together, id, "먼저").await;
    say(&mut together, id, "나중").await;
    together.commit().await.unwrap();

    let select = "SELECT count(DISTINCT messages.created_at)
                  FROM messages JOIN stages ON stages.id = stage_id
                  WHERE instance_id = $1 AND kind = 'definition'";
    let select = sqlx::query_scalar(select).bind(id);
    let times: i64 = select.fetch_one(&pool).await.unwrap();
    assert_eq!(times, 2);
}
