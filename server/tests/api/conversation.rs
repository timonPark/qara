use std::time::Duration;

use futures_util::future::join;
use qara_server::ai::{AiOptions, FailureKind, FakeAi, Provider, Stage};
use reqwest::{Method as Http, Response};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::time::{sleep, timeout};

use crate::account::Account;
use crate::ai_ask::{failing, holding, saying};
use crate::ai_connections::with_secret_key;
use crate::client::assert_refused;
use crate::instances::{KINDS, create};
use crate::server::{migrated_pool, start_with_ai};

/// 가짜 AI 를 쓰는 서버의 새 계정과, 그 계정의 인스턴스 하나.
pub struct Talk {
    pub pool: PgPool,
    pub fake: FakeAi,
    pub base: String,
    pub account: Account,
    pub id: i64,
}

impl Talk {
    /// 인스턴스를 하나 만든 데까지 준비한다.
    pub async fn new() -> Self {
        let (pool, fake) = (migrated_pool().await, FakeAi::default());
        let options = AiOptions {
            fake: Some(fake.clone()),
            ..with_secret_key(b'a')
        };
        let base = start_with_ai(pool.clone(), options).await;
        let account = Account::new(&base).await;
        let id = create(&account, "독서 모임").await["id"].as_i64().unwrap();
        Self {
            pool,
            fake,
            base,
            account,
            id,
        }
    }

    /// 이 단계의 대화에 딸린 주소.
    pub fn path(&self, kind: &str, last: &str) -> String {
        format!("/instances/{}/stages/{kind}/{last}", self.id)
    }

    /// 이 단계의 대화를 달라고 한다.
    pub async fn ask_to_read(&self, kind: &str) -> Response {
        let path = self.path(kind, "messages");
        self.account.send(Http::GET, &path, Value::Null).await
    }

    /// 이 단계의 대화.
    pub async fn read(&self, kind: &str) -> Value {
        let response = self.ask_to_read(kind).await;
        assert_eq!(response.status(), 200);
        response.json().await.unwrap()
    }

    /// 이 단계에서 말을 보낸다.
    pub async fn send(&self, kind: &str, body: &str) -> Response {
        let path = self.path(kind, "messages");
        self.account
            .send(Http::POST, &path, json!({ "body": body }))
            .await
    }

    /// 이 단계의 마지막 말에 대한 답을 달라고 한다.
    pub async fn ask_again(&self, kind: &str) -> Response {
        let path = self.path(kind, "answer");
        self.account.send(Http::POST, &path, Value::Null).await
    }

    /// 이 단계에 남은 말들. 말한 쪽과 내용.
    pub async fn said(&self, kind: &str) -> Vec<(String, String)> {
        let select = "SELECT speaker, body FROM messages JOIN stages ON stages.id = stage_id
                      WHERE instance_id = $1 AND kind = $2 ORDER BY messages.id";
        let select = sqlx::query_as(select).bind(self.id).bind(kind);
        select.fetch_all(&self.pool).await.unwrap()
    }

    /// 이 단계의 말을 모두 지워 빈 대화로 만든다.
    pub async fn clear(&self, kind: &str) {
        let delete = "DELETE FROM messages USING stages
                      WHERE stages.id = stage_id AND instance_id = $1 AND kind = $2";
        let delete = sqlx::query(delete).bind(self.id).bind(kind);
        delete.execute(&self.pool).await.unwrap();
    }
}

#[tokio::test]
async fn reads_what_was_said_in_the_stage() {
    let talk = Talk::new().await;

    let read = talk.read("problem").await;

    assert_eq!(read["opening"], Value::Null);
    let messages = read["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 1);
    let message = messages[0].as_object().unwrap();
    assert!(message["id"].is_i64() && message["created_at"].is_string());
    let shown = ["speaker", "body", "proposals"].map(|name| &message[name]);
    assert_eq!(shown, [&json!("person"), &json!("불편한 점"), &json!([])]);
    assert_eq!(message.len(), 5);
}

#[tokio::test]
async fn an_empty_stage_has_its_own_opening_and_calls_nobody() {
    let talk = Talk::new().await;
    talk.clear("problem").await;

    for (kind, words) in [
        ("problem", ["불편한지", "떠오르는"]),
        ("definition", ["누구", "문제가 풀렸다"]),
        ("prototype", ["프로토타입", "화면"]),
    ] {
        let read = talk.read(kind).await;
        assert_eq!(read["messages"], json!([]));
        let opening = read["opening"].as_str().unwrap();
        assert!(words.iter().all(|word| opening.contains(word)), "{opening}");
        assert!(talk.said(kind).await.is_empty());
    }
    assert!(talk.fake.calls().is_empty());
}

#[tokio::test]
async fn the_later_stages_have_no_opening() {
    let talk = Talk::new().await;

    for kind in &KINDS[3..] {
        let empty = json!({ "opening": null, "messages": [] });
        assert_eq!(talk.read(kind).await, empty);
    }
}

/// 말한 쪽과 내용.
pub fn line(speaker: &str, body: &str) -> (String, String) {
    (speaker.to_owned(), body.to_owned())
}

/// 흘러온 진행 알림들. 이름과 실린 값.
pub async fn notices(response: Response) -> Vec<(String, Value)> {
    assert_eq!(response.status(), 200);
    let text = response.text().await.unwrap();
    let read = |block: &str| {
        let (event, data) = block.split_once("\ndata: ")?;
        let name = event.strip_prefix("event: ")?.to_owned();
        Some((name, serde_json::from_str(data).unwrap()))
    };
    text.split("\n\n").filter_map(read).collect()
}

#[tokio::test]
async fn keeps_my_message_and_the_whole_answer() {
    let talk = Talk::new().await;
    let script = saying(&["언제 ", "불편한가요?"]);
    talk.fake.set_scripts(vec![script]);

    let notices = notices(talk.send("problem", " 주말마다요\n늘요 \n").await).await;

    let expected = [
        line("person", "불편한 점"),
        line("person", "주말마다요\n늘요"),
        line("ai", "언제 불편한가요?"),
    ];
    assert_eq!(talk.said("problem").await, expected);
    let read = talk.read("problem").await;
    let chunk = |text: &str| ("chunk".to_owned(), json!({ "text": text }));
    let done = ("done".to_owned(), read["messages"][2].clone());
    assert_eq!(notices, [chunk("언제 "), chunk("불편한가요?"), done]);
}

/// 이 글귀들이 글 안에 이 순서로 있다.
pub fn assert_in_order(text: &str, pieces: &[&str]) {
    let mut rest = text;
    for piece in pieces {
        let found = rest.split_once(piece);
        rest = found
            .unwrap_or_else(|| panic!("{piece} 가 차례에 없다:\n{text}"))
            .1;
    }
}

#[tokio::test]
async fn sends_the_ai_the_purpose_the_name_and_everything_said_in_order() {
    let talk = Talk::new().await;
    talk.fake.set_scripts(vec![saying(&["어디서 만나나요?"])]);

    notices(talk.send("problem", "주말마다요").await).await;
    notices(talk.send("problem", "카페에서요").await).await;

    let calls = serde_json::to_value(talk.fake.calls()).unwrap();
    let used = ["provider", "method", "stage"].map(|name| &calls[1][name]);
    assert_eq!(used, ["claude", "subscription", "problem"]);
    let sent = [
        "불편한 점을 정리",
        "독서 모임",
        "<person>\n불편한 점\n</person>",
        "<person>\n주말마다요\n</person>",
        "<ai>\n어디서 만나나요?\n</ai>",
        "<person>\n카페에서요\n</person>",
    ];
    assert_in_order(calls[1]["prompt"].as_str().unwrap(), &sent);
}

#[tokio::test]
async fn the_two_stages_do_not_mix() {
    let talk = Talk::new().await;
    notices(talk.send("definition", "정의에서 한 말").await).await;
    notices(talk.send("problem", "인식에서 한 말").await).await;

    let calls = talk.fake.calls();
    let stages = [&calls[0], &calls[1]].map(|call| call.stage);
    assert_eq!(stages, [Some(Stage::Definition), Some(Stage::Problem)]);
    assert_in_order(&calls[0].prompt, &["대상과 해결 기준", "정의에서 한 말"]);
    assert!(!calls[0].prompt.contains("불편한 점"));
    assert!(!calls[1].prompt.contains("정의에서 한 말"));
    let said = [talk.said("definition").await, talk.said("problem").await];
    assert!(said[0].iter().all(|(_, body)| body != "인식에서 한 말"));
    assert!(said[1].iter().all(|(_, body)| body != "정의에서 한 말"));
}

#[tokio::test]
async fn the_first_message_of_an_empty_stage_follows_the_opening() {
    let talk = Talk::new().await;
    for (index, kind) in ["definition", "prototype"].into_iter().enumerate() {
        let opening = talk.read(kind).await["opening"].clone();
        let opening = opening.as_str().unwrap();

        notices(talk.send(kind, "동네 사람들이요").await).await;

        let expected = [
            line("ai", opening),
            line("person", "동네 사람들이요"),
            line("ai", "가짜 AI의 답입니다."),
        ];
        assert_eq!(talk.said(kind).await, expected);
        assert_eq!(talk.read(kind).await["opening"], Value::Null);
        let prompt = &talk.fake.calls()[index].prompt;
        assert_in_order(prompt, &[opening, "동네 사람들이요"]);
    }
}

/// 다른 창이 이 단계에 말을 남기는 중. 저장을 마칠 때까지 이 단계를 붙들고 있는다.
async fn leave_slowly(talk: &Talk, kind: &str, body: &str) {
    let mut transaction = talk.pool.begin().await.unwrap();
    let hold = "SELECT id FROM stages WHERE instance_id = $1 AND kind = $2 FOR UPDATE";
    let hold = sqlx::query_scalar(hold).bind(talk.id).bind(kind);
    let stage: i64 = hold.fetch_one(&mut *transaction).await.unwrap();
    sleep(Duration::from_millis(500)).await;
    let insert = "INSERT INTO messages (stage_id, speaker, body) VALUES ($1, 'person', $2)";
    let insert = sqlx::query(insert).bind(stage).bind(body);
    insert.execute(&mut *transaction).await.unwrap();
    transaction.commit().await.unwrap();
}

#[tokio::test]
async fn first_messages_from_two_windows_do_not_both_leave_the_opening() {
    let talk = Talk::new().await;
    let late = async {
        sleep(Duration::from_millis(200)).await;
        talk.send("definition", "나중").await
    };

    let ((), response) = join(leave_slowly(&talk, "definition", "먼저"), late).await;

    notices(response).await;
    let expected = [
        line("person", "먼저"),
        line("person", "나중"),
        line("ai", "가짜 AI의 답입니다."),
    ];
    assert_eq!(talk.said("definition").await, expected);
}

#[tokio::test]
async fn refuses_a_blank_message() {
    let talk = Talk::new().await;

    for blank in ["", " \n\t "] {
        let response = talk.send("definition", blank).await;
        assert_refused(response, 422, "message_missing").await;
    }

    assert!(talk.said("definition").await.is_empty());
    assert!(talk.fake.calls().is_empty());
}

#[tokio::test]
async fn takes_no_message_in_the_later_stages() {
    let talk = Talk::new().await;

    for kind in &KINDS[3..] {
        let response = talk.send(kind, "버튼을 키워 주세요").await;
        assert_refused(response, 400, "stage_not_open").await;
        assert!(talk.said(kind).await.is_empty());
    }

    assert!(talk.fake.calls().is_empty());
}

#[tokio::test]
async fn answers_the_last_message_without_adding_mine() {
    let talk = Talk::new().await;

    let notices = notices(talk.ask_again("problem").await).await;

    let answer = "가짜 AI의 답입니다.";
    let expected = [line("person", "불편한 점"), line("ai", answer)];
    assert_eq!(talk.said("problem").await, expected);
    assert_eq!(notices.last().unwrap().1["body"], answer);
    assert_in_order(&talk.fake.calls()[0].prompt, &["독서 모임", "불편한 점"]);
}

#[tokio::test]
async fn has_nothing_to_answer_unless_the_last_message_is_mine() {
    let talk = Talk::new().await;
    notices(talk.ask_again("problem").await).await;

    for kind in ["problem", "definition"] {
        let before = talk.said(kind).await;
        let response = talk.ask_again(kind).await;
        assert_refused(response, 409, "nothing_to_answer").await;
        assert_eq!(talk.said(kind).await, before);
    }

    assert_eq!(talk.fake.calls().len(), 1);
}

#[tokio::test]
async fn an_answer_is_dropped_when_the_talk_has_moved_on() {
    let talk = Talk::new().await;
    talk.fake.set_scripts(vec![holding(&["하나"])]);
    let first = talk.ask_again("problem").await;
    let second = talk.ask_again("problem").await;

    talk.fake.release();

    let ends = [notices(first).await, notices(second).await].map(|mut all| all.pop().unwrap());
    assert_eq!(ends[0].0, "done");
    let failed = json!({ "kind": "other", "detail": null });
    assert_eq!(ends[1], ("failed".to_owned(), failed));
    let expected = [line("person", "불편한 점"), line("ai", "하나")];
    assert_eq!(talk.said("problem").await, expected);
}

#[tokio::test]
async fn a_blank_answer_is_no_answer() {
    let talk = Talk::new().await;
    talk.fake.set_scripts(vec![saying(&[" \n"])]);

    let end = notices(talk.ask_again("problem").await).await.pop();

    assert_eq!(end.unwrap().0, "failed");
    let expected = [line("person", "불편한 점")];
    assert_eq!(talk.said("problem").await, expected);
}

#[tokio::test]
async fn trouble_after_my_message_is_kept_is_told_as_a_failed_answer() {
    let talk = Talk::new().await;
    // 읽을 수 없는 설정이라 AI 를 부르기 전에 막힌다.
    let spoil = "INSERT INTO ai_settings (account_id, provider)
                 SELECT id, 'unknown' FROM accounts WHERE email = $1";
    let spoil = sqlx::query(spoil).bind(&talk.account.email);
    spoil.execute(&talk.pool).await.unwrap();

    let notices = notices(talk.send("problem", "주말마다요").await).await;

    let failed = json!({ "kind": "other", "detail": null });
    assert_eq!(notices, [("failed".to_owned(), failed)]);
    assert_eq!(talk.said("problem").await[1], line("person", "주말마다요"));
}

#[tokio::test]
async fn keeps_only_my_message_when_the_answer_fails() {
    use FailureKind::{CliUnavailable, NotConfigured, Other, RateLimited, Truncated};
    let talk = Talk::new().await;
    let kinds = [NotConfigured, CliUnavailable, RateLimited, Truncated, Other];
    for (index, kind) in kinds.into_iter().enumerate() {
        talk.fake
            .set_scripts(vec![failing(&["받다 만"], kind.into())]);

        let end = notices(talk.send("problem", "주말마다요").await)
            .await
            .pop();

        let failed = json!({ "kind": kind, "detail": null });
        assert_eq!(end, Some(("failed".to_owned(), failed)));
        let said = talk.said("problem").await;
        assert_eq!(said.len(), index + 2);
        assert!(said.iter().all(|(speaker, _)| speaker == "person"));
    }
}

#[tokio::test]
async fn the_prototype_stage_answers_again_after_a_failure() {
    let talk = Talk::new().await;
    let failure = FailureKind::RateLimited.into();
    talk.fake.set_scripts(vec![failing(&["받다 만"], failure)]);
    let end = notices(talk.send("prototype", "달력이요").await)
        .await
        .pop();
    assert_eq!(end.unwrap().0, "failed");
    let kept = talk.said("prototype").await;
    assert_eq!(kept.last(), Some(&line("person", "달력이요")));
    talk.fake.set_scripts(vec![saying(&["네"])]);

    let end = notices(talk.ask_again("prototype").await).await.pop();

    assert_eq!(end.unwrap().0, "done");
    let answered = [kept, vec![line("ai", "네")]].concat();
    assert_eq!(talk.said("prototype").await, answered);
}

/// 가짜 AI 가 마지막 호출을 도중에 멈췄다고 적을 때까지 기다린다.
pub async fn wait_until_stopped(fake: &FakeAi) {
    let stopped = async {
        while !fake.calls().last().unwrap().stopped {
            sleep(Duration::from_millis(20)).await;
        }
    };
    timeout(Duration::from_secs(5), stopped).await.unwrap();
}

#[tokio::test]
async fn keeps_nothing_when_the_reader_leaves_before_the_end() {
    let talk = Talk::new().await;
    talk.fake.set_scripts(vec![holding(&["하나"])]);
    let mut response = talk.send("problem", "주말마다요").await;
    assert!(response.chunk().await.unwrap().is_some());

    drop(response);

    wait_until_stopped(&talk.fake).await;
    talk.fake.release();
    sleep(Duration::from_millis(100)).await;
    let expected = [line("person", "불편한 점"), line("person", "주말마다요")];
    assert_eq!(talk.said("problem").await, expected);
}

/// 대화에 딸린 주소를 부르는 방법 셋. 방법, 주소의 끝, 본문.
fn every_request() -> [(Http, &'static str, Value); 3] {
    [
        (Http::GET, "messages", Value::Null),
        (Http::POST, "messages", json!({ "body": "남의 말" })),
        (Http::POST, "answer", Value::Null),
    ]
}

#[tokio::test]
async fn hides_the_talk_of_other_accounts() {
    let talk = Talk::new().await;
    let other = Account::new(&talk.base).await;
    let visitor = Account::logged_out(&talk.base);

    let requests = ["problem", "prototype"].map(|kind| every_request().map(|one| (kind, one)));
    for (kind, (http, last, body)) in requests.into_iter().flatten() {
        let path = talk.path(kind, last);
        let response = other.send(http.clone(), &path, body.clone()).await;
        assert_refused(response, 404, "not_found").await;
        let response = visitor.send(http, &path, body).await;
        assert_refused(response, 401, "not_logged_in").await;
    }

    assert_eq!(talk.said("problem").await.len(), 1);
    assert!(talk.said("prototype").await.is_empty());
    assert!(talk.fake.calls().is_empty());
}

#[tokio::test]
async fn an_unknown_kind_of_stage_is_not_found() {
    let talk = Talk::new().await;

    for (http, last, body) in every_request() {
        let path = talk.path("unknown", last);
        let response = talk.account.send(http, &path, body).await;
        assert_refused(response, 404, "not_found").await;
    }
}

#[tokio::test]
async fn asks_with_the_settings_of_the_logged_in_account() {
    let talk = Talk::new().await;
    let other = Account::new(&talk.base).await;
    for (account, provider) in [(&talk.account, "openai"), (&other, "gemini")] {
        let chosen = json!({ "provider": provider });
        let saved = account.send(Http::PUT, "/ai/settings", chosen).await;
        assert_eq!(saved.status(), 204);
    }

    notices(talk.ask_again("problem").await).await;
    notices(talk.send("problem", "주말마다요").await).await;

    let calls = talk.fake.calls();
    let used = [calls[0].provider, calls[1].provider];
    assert_eq!(used, [Provider::Openai, Provider::Openai]);
}

#[tokio::test]
async fn gives_no_answer_in_the_later_stages() {
    let talk = Talk::new().await;
    for kind in &KINDS[3..] {
        let response = talk.ask_again(kind).await;
        assert_refused(response, 400, "stage_not_open").await;
    }
}

#[tokio::test]
async fn takes_a_message_of_any_length() {
    let talk = Talk::new().await;
    let long = "가".repeat(1024 * 1024);

    notices(talk.send("problem", &long).await).await;

    assert_eq!(talk.said("problem").await[1].1.len(), long.len());
}
