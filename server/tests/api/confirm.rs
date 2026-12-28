use std::time::Duration;

use futures_util::future::join_all;
use reqwest::{Method as Http, Response};
use serde_json::{Value, json};
use tokio::time::timeout;

use crate::account::Account;
use crate::ai_ask::holding;
use crate::client::assert_refused;
use crate::conversation::Talk;
use crate::instances::open;

/// DB 에 저장된 단계 한 줄. 확정한 시각, 다시 확인 표시, 그 이유.
pub type SavedStage = (Option<String>, bool, Option<String>);

impl Talk {
    /// 이 단계를 확정해 달라고 한다.
    pub async fn confirm(&self, kind: &str) -> Response {
        let path = self.path(kind, "confirm");
        self.account.send(Http::POST, &path, Value::Null).await
    }

    /// 이 단계에서 제안 하나를 받아 합의로 남긴다.
    pub async fn agree_in(&self, kind: &str) {
        let heard = self.hear(kind, "[제안] 하나").await;
        assert_eq!(self.agree(kind, &heard, 1).await.status(), 200);
    }

    /// 이 단계가 저장된 모양.
    pub async fn saved_stage(&self, kind: &str) -> SavedStage {
        let select = "SELECT confirmed_at::text, needs_recheck, recheck_reason
                      FROM stages WHERE instance_id = $1 AND kind = $2";
        let select = sqlx::query_as(select).bind(self.id).bind(kind);
        select.fetch_one(&self.pool).await.unwrap()
    }
}

#[tokio::test]
async fn confirms_a_stage_with_an_agreement_and_the_next_one_becomes_current() {
    let talk = Talk::new().await;
    talk.agree_in("problem").await;

    let response = talk.confirm("problem").await;

    assert_eq!(response.status(), 200);
    let confirmed: Value = response.json().await.unwrap();
    let opened: Value = open(&talk.account, &talk.id.to_string())
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(confirmed, opened);
    let current = json!({ "kind": "definition", "state": "in_progress" });
    assert_eq!(confirmed["current"], current);
    assert_eq!(confirmed["stages"][0]["state"], "confirmed");
    assert!(talk.saved_stage("problem").await.0.is_some());
}

/// 거절의 답. 이유 말고 다른 것이 없어야 한다.
async fn assert_not_confirmed(response: Response, reason: &str) {
    assert_eq!(response.status(), 409);
    let answer: Value = response.json().await.unwrap();
    assert_eq!(answer, json!({ "reason": reason }));
}

#[tokio::test]
async fn refuses_a_stage_without_an_agreement() {
    let talk = Talk::new().await;
    talk.hear("problem", "[제안] 하나").await;

    assert_not_confirmed(talk.confirm("problem").await, "not_ready").await;

    assert_eq!(talk.saved_stage("problem").await, (None, false, None));
}

#[tokio::test]
async fn refuses_a_stage_whose_earlier_stage_is_not_confirmed() {
    let talk = Talk::new().await;
    talk.agree_in("definition").await;

    let response = talk.confirm("definition").await;

    assert_not_confirmed(response, "earlier_not_confirmed").await;
    assert_eq!(talk.saved_stage("definition").await, (None, false, None));
}

impl Talk {
    /// 이 단계에 문제인식의 합의가 바뀌어 다시 확인이 표시된 것처럼 DB 를 바꾼다.
    async fn mark_recheck(&self, kind: &str) {
        let update = "UPDATE stages SET needs_recheck = true, recheck_reason = 'problem:agreement'
                      WHERE instance_id = $1 AND kind = $2";
        let update = sqlx::query(update).bind(self.id).bind(kind);
        update.execute(&self.pool).await.unwrap();
    }

    /// 이 단계에 합의를 남기고 확정한다.
    pub async fn settle(&self, kind: &str) {
        self.agree_in(kind).await;
        assert_eq!(self.confirm(kind).await.status(), 200);
    }
}

#[tokio::test]
async fn confirming_a_marked_stage_again_clears_the_mark_and_renews_the_time() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.settle("definition").await;
    let (before, ..) = talk.saved_stage("definition").await;
    talk.mark_recheck("definition").await;

    let response = talk.confirm("definition").await;

    assert_eq!(response.status(), 200);
    let (after, needs_recheck, reason) = talk.saved_stage("definition").await;
    assert_eq!((needs_recheck, reason), (false, None));
    assert!(after.is_some() && after != before);
}

#[tokio::test]
async fn confirming_a_confirmed_stage_again_changes_nothing() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    let before = talk.saved_stage("problem").await;

    let response = talk.confirm("problem").await;

    assert_eq!(response.status(), 200);
    assert_eq!(talk.saved_stage("problem").await, before);
}

#[tokio::test]
async fn never_confirms_the_stages_whose_condition_is_not_made_yet() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.settle("definition").await;

    let opened: Value = open(&talk.account, &talk.id.to_string())
        .await
        .json()
        .await
        .unwrap();
    let current = json!({ "kind": "prototype", "state": "in_progress" });
    assert_eq!(opened["current"], current);
    // 합의가 있어도 버전 없이는 확정하지 않는다.
    talk.agree_in("prototype").await;
    for kind in ["prototype", "prd", "trd", "design"] {
        assert_not_confirmed(talk.confirm(kind).await, "not_ready").await;
        assert_eq!(talk.saved_stage(kind).await, (None, false, None));
        talk.put_confirmed(kind).await;
    }
}

impl Talk {
    /// 이 단계를 DB 에서 확정한 것으로 바꾼다. 아직 확정할 수 없는 단계의 뒤를 보려고 쓴다.
    pub async fn put_confirmed(&self, kind: &str) {
        let update = "UPDATE stages SET confirmed_at = now() WHERE instance_id = $1 AND kind = $2";
        let update = sqlx::query(update).bind(self.id).bind(kind);
        update.execute(&self.pool).await.unwrap();
    }
}

#[tokio::test]
async fn refuses_a_stage_whose_earlier_stage_must_be_checked_again() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.agree_in("definition").await;
    talk.mark_recheck("problem").await;

    let response = talk.confirm("definition").await;

    assert_not_confirmed(response, "earlier_not_confirmed").await;
    assert_eq!(talk.saved_stage("definition").await, (None, false, None));
}

impl Talk {
    /// 이 단계의 첫 합의를 이렇게 바꾸고, 그 답을 돌려준다.
    pub async fn change_agreement(&self, kind: &str, change: Value) -> Value {
        let path = self.path(kind, "agreements");
        let read = self.account.send(Http::GET, &path, Value::Null).await;
        let all: Value = read.json().await.unwrap();
        let path = format!("/instances/{}/agreements/{}", self.id, all[0]["id"]);
        let changed = self.account.send(Http::PATCH, &path, change).await;
        assert_eq!(changed.status(), 200);
        changed.json().await.unwrap()
    }
}

#[tokio::test]
async fn refuses_a_stage_whose_agreements_were_all_discarded() {
    let talk = Talk::new().await;
    talk.agree_in("problem").await;
    let discard = json!({ "state": "discarded" });
    talk.change_agreement("problem", discard).await;

    assert_not_confirmed(talk.confirm("problem").await, "not_ready").await;

    assert_eq!(talk.saved_stage("problem").await, (None, false, None));
}

#[tokio::test]
async fn a_confirmed_stage_stays_confirmed_after_a_talk_and_a_rewrite() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    let before = talk.saved_stage("problem").await;

    talk.hear("problem", "더 말해 주세요").await;
    assert_eq!(talk.saved_stage("problem").await, before);
    let rewrite = json!({ "body": "고친 문장" });
    talk.change_agreement("problem", rewrite).await;

    assert_eq!(talk.saved_stage("problem").await, before);
}

#[tokio::test]
async fn others_cannot_confirm_my_stage() {
    let talk = Talk::new().await;
    talk.agree_in("problem").await;
    let other = Account::new(&talk.base).await;

    let path = talk.path("problem", "confirm");
    let response = other.send(Http::POST, &path, Value::Null).await;

    assert_refused(response, 404, "not_found").await;
    assert_eq!(talk.saved_stage("problem").await, (None, false, None));
}

/// 답에 실린 문제인식 단계를 확정한 시각.
async fn problem_confirmed_at(response: Response) -> Value {
    assert_eq!(response.status(), 200);
    let confirmed: Value = response.json().await.unwrap();
    confirmed["stages"][0]["confirmed_at"].clone()
}

#[tokio::test]
async fn confirming_twice_at_once_keeps_the_first_time() {
    let talk = Talk::new().await;
    talk.agree_in("problem").await;

    let responses = join_all((0..8).map(|_| talk.confirm("problem"))).await;

    let times = join_all(responses.into_iter().map(problem_confirmed_at)).await;
    assert!(times[0].is_string());
    assert!(times.iter().all(|time| time == &times[0]), "{times:?}");
}

#[tokio::test]
async fn a_marked_stage_without_an_agreement_is_refused_and_keeps_its_mark() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.mark_recheck("definition").await;

    assert_not_confirmed(talk.confirm("definition").await, "not_ready").await;

    let kept = (None, true, Some("problem:agreement".to_owned()));
    assert_eq!(talk.saved_stage("definition").await, kept);
}

#[tokio::test]
async fn confirms_a_marked_stage_that_was_never_confirmed() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.agree_in("definition").await;
    talk.mark_recheck("definition").await;

    assert_eq!(talk.confirm("definition").await.status(), 200);

    let (confirmed_at, needs_recheck, reason) = talk.saved_stage("definition").await;
    assert!(confirmed_at.is_some());
    assert_eq!((needs_recheck, reason), (false, None));
}

#[tokio::test]
async fn confirms_a_stage_while_another_one_waits_for_its_answer() {
    let talk = Talk::new().await;
    talk.agree_in("problem").await;
    talk.fake.set_scripts(vec![holding(&["하나"])]);
    let mut waiting = talk.send("definition", "모임장이요").await;
    assert!(waiting.chunk().await.unwrap().is_some());

    let confirmed = timeout(Duration::from_secs(5), talk.confirm("problem")).await;

    assert_eq!(confirmed.unwrap().status(), 200);
}
