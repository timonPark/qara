//! 화면을 벗어나도 이어지는 만들기.
use std::time::Duration;

use qara_server::ai::FailureKind;
use qara_server::notices::{Notice, Progress};
use qara_server::ongoing::OngoingTasks;
use reqwest::{Method as Http, Response};
use serde_json::{Value, json};
use tokio::time::{sleep, timeout};

use crate::account::Account;
use crate::ai_ask::{failing, holding, saying};
use crate::client::assert_refused;
use crate::conversation::{Talk, line, notices};
use crate::instances::open;
use crate::prd::PRD;
use crate::versions::PAGE;

impl Talk {
    /// 이 단계의 만들기에 이 방법으로 묻는다.
    async fn making(&self, http: Http, kind: &str) -> Response {
        let path = self.path(kind, "making");
        self.account.send(http, &path, Value::Null).await
    }

    /// 이 단계에서 만드는 것을 이어서 본다.
    async fn watch(&self, kind: &str) -> Response {
        self.making(Http::GET, kind).await
    }

    /// 프로토타입을 만들기 시작해, AI 가 답하는 도중에 멈춰 둔다.
    async fn start_making(&self) -> Response {
        self.agree_in("definition").await;
        self.fake.set_scripts(vec![holding(&[PAGE])]);
        let mut response = self.ask_to_make("prototype").await;
        assert!(response.chunk().await.unwrap().is_some());
        response
    }

    /// 프로토타입의 버전이 이만큼 생길 때까지 기다린다.
    async fn wait_for_versions(&self, count: usize) {
        let made = async {
            while self.saved_versions().await.len() < count {
                sleep(Duration::from_millis(20)).await;
            }
        };
        timeout(Duration::from_secs(5), made).await.unwrap();
    }
}

#[tokio::test]
async fn leaving_in_the_middle_still_makes_one_version() {
    let talk = Talk::new().await;

    drop(talk.start_making().await);
    // 끊긴 것을 서버가 알아차릴 시간을 준다.
    sleep(Duration::from_millis(300)).await;

    assert!(!talk.fake.calls().last().unwrap().stopped);
    talk.fake.release();
    talk.wait_for_versions(1).await;
    assert_eq!(talk.said("prototype").await.len(), 1);
}

#[tokio::test]
async fn leaving_in_the_middle_still_writes_the_prd() {
    let talk = Talk::ready_for_prd().await;

    drop(talk.start_writing().await);
    sleep(Duration::from_millis(300)).await;
    talk.fake.release();

    let written = async {
        while talk.saved_prds().await.is_empty() {
            sleep(Duration::from_millis(20)).await;
        }
    };
    timeout(Duration::from_secs(5), written).await.unwrap();
}

#[tokio::test]
async fn stopping_ends_the_ai_and_makes_nothing() {
    let talk = Talk::new().await;
    let started = talk.start_making().await;
    let watched = talk.watch("prototype").await;

    let stopped = talk.making(Http::DELETE, "prototype").await;

    assert_eq!(stopped.status(), 204);
    // 답을 받았을 때는 이미 멈춰 있어, 기다리지 않고 바로 다시 만들 수 있다.
    assert!(talk.fake.calls().last().unwrap().stopped);
    let end = |basis: Value| Some(("stopped".to_owned(), basis));
    assert_eq!(notices(started).await.pop(), end(json!({})));
    let watched = notices(watched).await.pop();
    assert_eq!(watched, end(json!({ "basis": "first" })));
    assert_eq!(talk.watch("prototype").await.status(), 204);
    assert!(talk.saved_versions().await.is_empty());
    assert!(talk.said("prototype").await.is_empty());
    assert_eq!(talk.make_from(&[PAGE]).await.0, "done");
}

#[tokio::test]
async fn stopping_after_the_end_keeps_the_version() {
    let talk = Talk::new().await;
    assert_eq!(talk.making(Http::DELETE, "prototype").await.status(), 204);
    talk.agree_in("definition").await;
    talk.make_from(&[PAGE]).await;

    assert_eq!(talk.making(Http::DELETE, "prototype").await.status(), 204);

    assert_eq!(talk.saved_versions().await.len(), 1);
}

#[tokio::test]
async fn a_stopped_rewrite_keeps_the_confirmation_and_the_feedback() {
    let talk = Talk::ready_for_prd().await;
    talk.write_from(&[PRD]).await;
    talk.confirm("prd").await;
    let (confirmed_at, ..) = talk.saved_stage("prd").await;
    assert!(confirmed_at.is_some());
    talk.fake.set_scripts(vec![holding(&[PRD])]);
    let body = json!({ "feedback": "줄여 주세요" });
    drop(talk.ask_to_revise("prd", body).await);

    talk.making(Http::DELETE, "prd").await;

    assert_eq!(talk.saved_stage("prd").await.0, confirmed_at);
    assert_eq!(talk.saved_prds().await.len(), 1);
    let said = talk.said("prd").await;
    assert_eq!(said.last().unwrap(), &line("person", "줄여 주세요"));
    let shorter = PRD.replacen("독서", "짧은 독서", 1);
    talk.fake.set_scripts(vec![saying(&[&shorter])]);
    let retried = talk.ask_to_revise("prd", json!({ "retry": true })).await;
    assert_eq!(notices(retried).await.pop().unwrap().0, "done");
}

/// 지금까지 이만큼 받았다는 알림.
fn written(characters: usize, basis: &str) -> (String, Value) {
    let progress = json!({ "step": "writing", "done": characters, "basis": basis });
    ("progress".to_owned(), progress)
}

#[tokio::test]
async fn every_window_sees_the_rest_of_the_making() {
    let talk = Talk::new().await;
    drop(talk.start_making().await);

    let windows = [talk.watch("prototype").await, talk.watch("prototype").await];
    talk.fake.release();

    for window in windows {
        let seen = notices(window).await;
        assert_eq!(seen[0], written(PAGE.chars().count(), "first"));
        let done = json!({ "number": 1, "basis": "first" });
        assert_eq!(seen.last().unwrap(), &("done".to_owned(), done));
    }
    assert_eq!(talk.saved_versions().await.len(), 1);
}

#[tokio::test]
async fn there_is_nothing_to_watch_before_and_after_the_making() {
    let talk = Talk::new().await;
    assert_eq!(talk.watch("prototype").await.status(), 204);
    talk.agree_in("definition").await;

    talk.make_from(&[PAGE]).await;

    assert_eq!(talk.watch("prototype").await.status(), 204);
    assert_eq!(talk.watch("prd").await.status(), 204);
}

#[tokio::test]
async fn tells_the_last_failure_until_the_next_making() {
    let talk = Talk::new().await;
    talk.agree_in("definition").await;
    let limited = failing(&[PAGE], FailureKind::RateLimited.into());
    talk.fake.set_scripts(vec![limited]);
    notices(talk.ask_to_make("prototype").await).await;

    let failed = json!({ "kind": "rate_limited", "detail": null, "basis": "first" });
    for _ in 0..2 {
        let seen = notices(talk.watch("prototype").await).await;
        assert_eq!(seen, [("failed".to_owned(), failed.clone())]);
    }

    talk.make_from(&[PAGE]).await;
    assert_eq!(talk.watch("prototype").await.status(), 204);
}

#[tokio::test]
async fn tells_what_the_version_is_made_from() {
    let talk = Talk::new().await;
    talk.agree_in("definition").await;
    talk.make_from(&[PAGE]).await;
    let asked = [
        (json!({ "feedback": "키워 주세요" }), "feedback"),
        (json!({ "retry": true }), "retry"),
        (json!({}), "remake"),
    ];
    for (body, basis) in asked {
        // 똑같은 것이 오면 버전이 되지 않아, 피드백이 남는다.
        talk.fake.set_scripts(vec![saying(&[PAGE])]);
        notices(talk.ask_to_revise("prototype", body).await).await;

        let seen = notices(talk.watch("prototype").await).await;

        let failed = json!({ "kind": "unchanged", "detail": null, "basis": basis });
        assert_eq!(seen, [("failed".to_owned(), failed)]);
    }
}

#[tokio::test]
async fn a_refused_making_leaves_nothing_to_watch() {
    let talk = Talk::new().await;

    assert_refused(talk.ask_to_make("prototype").await, 409, "not_ready").await;

    assert_eq!(talk.watch("prototype").await.status(), 204);
}

#[tokio::test]
async fn a_refused_making_keeps_the_last_failure() {
    let talk = Talk::new().await;
    talk.agree_in("definition").await;
    talk.make_from(&[PAGE]).await;
    talk.make_from(&["화면이 아닌 답"]).await;

    let first = talk.ask_to_revise("prototype", json!({ "first": true }));
    assert_refused(first.await, 409, "has_versions").await;

    let seen = notices(talk.watch("prototype").await).await;
    assert_eq!(seen[0].1["kind"], "bad_format");
}

#[tokio::test]
async fn logging_out_does_not_end_the_making() {
    let talk = Talk::new().await;
    drop(talk.start_making().await);

    let path = "/auth/logout";
    let response = talk.account.send(Http::POST, path, Value::Null).await;
    assert!(response.status().is_success());
    talk.fake.release();

    talk.wait_for_versions(1).await;
}

/// 인스턴스를 읽은 답에서 만드는 중인 단계들과, 여섯 단계의 상태.
async fn making_and_states(talk: &Talk) -> (Vec<String>, Vec<Value>) {
    let opened = open(&talk.account, &talk.id.to_string()).await;
    let opened: Value = opened.json().await.unwrap();
    let stages = opened["stages"].as_array().unwrap();
    let making = stages.iter().filter(|stage| stage["making"] == true);
    let making = making.map(|stage| stage["kind"].as_str().unwrap().to_owned());
    let states = stages.iter().map(|stage| stage["state"].clone());
    (making.collect(), states.collect())
}

#[tokio::test]
async fn the_instance_tells_which_stage_is_being_made_without_changing_the_states() {
    let talk = Talk::ready_for_prd().await;
    let (nothing, before) = making_and_states(&talk).await;
    assert!(nothing.is_empty());

    drop(talk.start_writing().await);
    let (making, during) = making_and_states(&talk).await;
    talk.making(Http::DELETE, "prd").await;

    assert_eq!(making, ["prd"]);
    assert_eq!(during, before);
    assert_eq!(making_and_states(&talk).await, (vec![], before));
}

#[tokio::test]
async fn the_instance_tells_that_the_prototype_is_being_made() {
    let talk = Talk::new().await;

    drop(talk.start_making().await);

    assert_eq!(making_and_states(&talk).await.0, ["prototype"]);
}

#[tokio::test]
async fn hides_the_making_of_other_accounts() {
    let talk = Talk::new().await;
    drop(talk.start_making().await);
    let other = Account::new(&talk.base).await;
    let visitor = Account::logged_out(&talk.base);
    let path = talk.path("prototype", "making");

    for http in [Http::GET, Http::DELETE] {
        let response = other.send(http.clone(), &path, Value::Null).await;
        assert_refused(response, 404, "not_found").await;
        let response = visitor.send(http.clone(), &path, Value::Null).await;
        assert_refused(response, 401, "not_logged_in").await;
        let response = talk.making(http, "problem").await;
        assert_refused(response, 404, "not_found").await;
    }

    assert!(!talk.fake.calls().last().unwrap().stopped);
}

#[test]
fn a_stage_is_running_until_its_task_ends_or_dies() {
    let tasks = OngoingTasks::default();
    let start = |stage_id: i64| {
        let (step, done, total) = ("writing".to_owned(), None, None);
        tasks.start(stage_id, "first", Progress { step, done, total })
    };
    assert!(tasks.running().is_empty());

    let turn = start(1).unwrap();
    assert_eq!(tasks.running(), [1].into());
    assert!(start(1).is_none());

    turn.finish(Notice::Stopped);
    assert!(tasks.running().is_empty());
    drop(start(1).unwrap());
    assert!(tasks.running().is_empty());
}
