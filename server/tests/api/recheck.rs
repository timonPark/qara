use std::time::Duration;

use futures_util::future::{join, join_all};
use qara_server::ai::Stage;
use qara_server::stages::{Aftermath, ChangedContent, StageChange, clear_recheck, stage_changed};
use reqwest::Method as Http;
use serde_json::{Value, json};
use tokio::time::sleep;

use crate::confirm::SavedStage;
use crate::conversation::Talk;
use crate::instances::KINDS;

/// 합의를 바꾼 답에서, 확정이 풀렸는지와 다시 확인을 표시한 단계들.
fn aftermath(answer: &Value) -> (bool, Vec<&str>) {
    let marked = answer["recheck"].as_array().unwrap().iter();
    let marked = marked.map(|kind| kind.as_str().unwrap()).collect();
    (answer["unconfirmed"].as_bool().unwrap(), marked)
}

/// 이 단계에 이 이유로 다시 확인이 표시된 모양.
fn marked_for(reason: &str, before: SavedStage) -> SavedStage {
    (before.0, true, Some(reason.to_owned()))
}

/// 문장을 고친다.
fn rewrite() -> Value {
    json!({ "body": "고친 문장" })
}

#[tokio::test]
async fn rewriting_an_agreement_of_a_confirmed_stage_marks_the_later_one() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.settle("definition").await;
    let problem = talk.saved_stage("problem").await;
    let definition = talk.saved_stage("definition").await;

    let answer = talk.change_agreement("problem", rewrite()).await;

    assert_eq!(aftermath(&answer), (false, vec!["definition"]));
    assert_eq!(talk.saved_stage("problem").await, problem);
    let marked = marked_for("problem:agreement", definition);
    assert_eq!(talk.saved_stage("definition").await, marked);
}

#[tokio::test]
async fn recording_another_agreement_in_a_confirmed_stage_marks_the_later_one() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.settle("definition").await;
    let problem = talk.saved_stage("problem").await;
    let heard = talk.hear("problem", "[제안] 둘").await;

    let response = talk.agree("problem", &heard, 1).await;

    let answer: Value = response.json().await.unwrap();
    assert_eq!(aftermath(&answer), (false, vec!["definition"]));
    assert_eq!(talk.saved_stage("problem").await, problem);
    let (_, needs_recheck, reason) = talk.saved_stage("definition").await;
    assert_eq!(
        (needs_recheck, reason.as_deref()),
        (true, Some("problem:agreement"))
    );
}

#[tokio::test]
async fn marks_a_later_stage_that_has_an_agreement_but_was_never_confirmed() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.agree_in("definition").await;

    let answer = talk.change_agreement("problem", rewrite()).await;

    assert_eq!(aftermath(&answer), (false, vec!["definition"]));
    let marked = marked_for("problem:agreement", (None, false, None));
    assert_eq!(talk.saved_stage("definition").await, marked);
}

#[tokio::test]
async fn marks_the_prototype_stage_only_while_it_has_an_agreement() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.settle("definition").await;
    talk.agree_in("prototype").await;

    let answer = talk.change_agreement("definition", rewrite()).await;

    assert_eq!(aftermath(&answer), (false, vec!["prototype"]));
    let marked = marked_for("definition:agreement", (None, false, None));
    assert_eq!(talk.saved_stage("prototype").await, marked);

    talk.change_agreement("prototype", discard()).await;
    let again = json!({ "body": "또 고친 문장" });
    let answer = talk.change_agreement("definition", again).await;
    assert_eq!(aftermath(&answer), (false, vec![]));
}

/// 합의를 버린다.
fn discard() -> Value {
    json!({ "state": "discarded" })
}

#[tokio::test]
async fn discarding_the_last_agreement_also_takes_back_the_confirmation() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.settle("definition").await;

    let answer = talk.change_agreement("problem", discard()).await;

    assert_eq!(aftermath(&answer), (true, vec!["definition"]));
    assert_eq!(talk.saved_stage("problem").await, (None, false, None));
    let (confirmed_at, needs_recheck, _) = talk.saved_stage("definition").await;
    assert!(confirmed_at.is_some() && needs_recheck);
}

#[tokio::test]
async fn saving_what_is_already_so_marks_nothing() {
    let talk = Talk::new().await;
    let heard = talk.hear("problem", "[제안] 하나").await;
    assert_eq!(talk.agree("problem", &heard, 1).await.status(), 200);
    assert_eq!(talk.confirm("problem").await.status(), 200);
    talk.settle("definition").await;
    let definition = talk.saved_stage("definition").await;

    let picked: Value = talk.agree("problem", &heard, 1).await.json().await.unwrap();
    let same = json!({ "body": " 하나\n" });
    let rewritten = talk.change_agreement("problem", same).await;

    assert_eq!(aftermath(&picked), (false, vec![]));
    assert_eq!(aftermath(&rewritten), (false, vec![]));
    assert_eq!(talk.saved_stage("definition").await, definition);
}

#[tokio::test]
async fn changing_a_stage_that_is_not_confirmed_marks_nothing() {
    let talk = Talk::new().await;
    talk.agree_in("problem").await;
    talk.agree_in("definition").await;

    for change in [rewrite(), discard()] {
        let answer = talk.change_agreement("problem", change).await;

        assert_eq!(aftermath(&answer), (false, vec![]));
        let untouched = (None, false, None);
        assert_eq!(talk.saved_stage("definition").await, untouched);
    }
}

#[tokio::test]
async fn discarding_one_of_two_and_bringing_it_back_mark_the_later_one_each_time() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.agree_in("problem").await;
    talk.settle("definition").await;
    let problem = talk.saved_stage("problem").await;

    for change in [discard(), json!({ "state": "agreed" })] {
        let answer = talk.change_agreement("problem", change).await;

        assert_eq!(aftermath(&answer), (false, vec!["definition"]));
        assert_eq!(talk.saved_stage("problem").await, problem);
        assert!(talk.saved_stage("definition").await.1);
        assert_eq!(talk.confirm("definition").await.status(), 200);
    }
}

#[tokio::test]
async fn picking_the_proposal_of_a_discarded_agreement_marks_the_later_one() {
    let talk = Talk::new().await;
    let heard = talk.hear("problem", "[제안] 하나\n[제안] 둘").await;
    for no in [1, 2] {
        assert_eq!(talk.agree("problem", &heard, no).await.status(), 200);
    }
    talk.change_agreement("problem", discard()).await;
    assert_eq!(talk.confirm("problem").await.status(), 200);
    talk.settle("definition").await;

    let back: Value = talk.agree("problem", &heard, 1).await.json().await.unwrap();

    assert_eq!(aftermath(&back), (false, vec!["definition"]));
    assert!(talk.saved_stage("definition").await.1);
}

#[tokio::test]
async fn never_marks_a_later_stage_without_content() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.agree_in("definition").await;
    talk.change_agreement("definition", discard()).await;

    let answer = talk.change_agreement("problem", rewrite()).await;

    assert_eq!(aftermath(&answer), (false, vec![]));
    for kind in &KINDS[1..] {
        assert_eq!(talk.saved_stage(kind).await, (None, false, None));
    }
}

#[tokio::test]
async fn marks_every_later_stage_that_was_confirmed() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    let later = ["definition", "prd", "design"];
    for kind in later {
        talk.put_confirmed(kind).await;
    }

    let answer = talk.change_agreement("problem", rewrite()).await;

    assert_eq!(aftermath(&answer), (false, later.to_vec()));
    for kind in later {
        let (_, needs_recheck, reason) = talk.saved_stage(kind).await;
        assert!(needs_recheck);
        assert_eq!(reason.as_deref(), Some("problem:agreement"));
    }
    assert_eq!(talk.saved_stage("trd").await, (None, false, None));
}

#[tokio::test]
async fn the_latest_change_becomes_the_reason_and_the_changed_stage_keeps_its_own_mark() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.settle("definition").await;
    talk.put_confirmed("prototype").await;
    talk.change_agreement("problem", rewrite()).await;
    let definition = talk.saved_stage("definition").await;
    let prototype = talk.saved_stage("prototype").await;
    assert_eq!(prototype.2.as_deref(), Some("problem:agreement"));

    let answer = talk.change_agreement("definition", rewrite()).await;

    assert_eq!(aftermath(&answer), (false, vec!["prototype"]));
    let renewed = marked_for("definition:agreement", prototype);
    assert_eq!(talk.saved_stage("prototype").await, renewed);
    assert!(definition.1);
    assert_eq!(talk.saved_stage("definition").await, definition);
}

impl Talk {
    /// 이 인스턴스의 단계에 다시 확인을 표시하는 저장이 실패하게 한다.
    /// 트리거를 지우면 함께 도는 테스트의 저장과 서로 막을 수 있어, 이 인스턴스에만 걸고 그대로 둔다.
    async fn break_marking(&self) {
        let fail = "CREATE OR REPLACE FUNCTION refuse_mark() RETURNS trigger LANGUAGE plpgsql
                    AS $$ BEGIN RAISE EXCEPTION 'test'; END $$";
        sqlx::query(fail).execute(&self.pool).await.unwrap();
        let id = self.id;
        let trigger = format!(
            "CREATE TRIGGER refuse_mark_{id} BEFORE UPDATE ON stages FOR EACH ROW
             WHEN (NEW.instance_id = {id} AND NEW.needs_recheck) EXECUTE FUNCTION refuse_mark()"
        );
        let trigger = sqlx::query(sqlx::AssertSqlSafe(trigger));
        trigger.execute(&self.pool).await.unwrap();
    }
}

#[tokio::test]
async fn an_agreement_stays_as_it_was_when_marking_fails() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.settle("definition").await;
    let before = talk.agreements("problem").await;
    talk.break_marking().await;

    let path = format!("/instances/{}/agreements/{}", talk.id, before[0]["id"]);
    let response = talk.account.send(Http::PATCH, &path, rewrite()).await;

    assert_eq!(response.status(), 500);
    assert_eq!(talk.agreements("problem").await, before);
}

#[tokio::test]
async fn clearing_removes_only_the_mark_and_its_reason() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.put_confirmed("prd").await;
    let before = talk.saved_stage("prd").await;
    talk.change_agreement("problem", rewrite()).await;
    assert!(talk.saved_stage("prd").await.1);
    let mut connection = talk.pool.acquire().await.unwrap();

    // 두 번째에는 표시가 없다.
    for _ in 0..2 {
        let cleared = clear_recheck(&mut connection, talk.id, Stage::Prd).await;
        cleared.unwrap();

        assert_eq!(talk.saved_stage("prd").await, before);
    }
}

impl Talk {
    /// PRD 의 새 버전이 생겨 다시 확정해야 한다고 알린다. 이 단계의 이슈가 만들 처리를 대신한다.
    pub async fn renew_prd(&self) -> Aftermath {
        let change = StageChange {
            instance_id: self.id,
            kind: Stage::Prd,
            what: ChangedContent::Version,
            unconfirms: true,
        };
        let mut connection = self.pool.acquire().await.unwrap();
        stage_changed(&mut connection, change).await.unwrap()
    }
}

#[tokio::test]
async fn a_new_version_takes_back_the_confirmation_and_becomes_the_reason() {
    let talk = Talk::new().await;
    talk.put_confirmed("prd").await;
    talk.put_confirmed("trd").await;
    let trd = talk.saved_stage("trd").await;

    let after = talk.renew_prd().await;

    assert_eq!((after.unconfirmed, after.recheck), (true, vec![Stage::Trd]));
    assert_eq!(talk.saved_stage("prd").await, (None, false, None));
    let marked = marked_for("prd:version", trd);
    assert_eq!(talk.saved_stage("trd").await, marked);
}

#[tokio::test]
async fn a_new_version_of_a_stage_that_is_not_confirmed_changes_nothing() {
    let talk = Talk::new().await;
    talk.put_confirmed("trd").await;
    let trd = talk.saved_stage("trd").await;

    let after = talk.renew_prd().await;

    assert_eq!(after, Aftermath::default());
    assert_eq!(talk.saved_stage("trd").await, trd);
}

#[tokio::test]
async fn only_talking_in_a_confirmed_stage_changes_no_stage() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.settle("definition").await;
    let stages = async || {
        let [problem, definition] = ["problem", "definition"].map(|kind| talk.saved_stage(kind));
        (problem.await, definition.await)
    };
    let before = stages().await;

    talk.hear("problem", "그렇군요.\n[제안] 누르지 않은 것")
        .await;

    assert_eq!(stages().await, before);
}

#[tokio::test]
async fn clearing_holds_the_stages_from_the_first_one() {
    let talk = Talk::new().await;
    let mut transaction = talk.pool.begin().await.unwrap();

    let cleared = clear_recheck(&mut transaction, talk.id, Stage::Prd).await;
    cleared.unwrap();

    let hold =
        "SELECT id FROM stages WHERE instance_id = $1 AND kind = 'problem' FOR UPDATE NOWAIT";
    let held = sqlx::query(hold).bind(talk.id).execute(&talk.pool).await;
    assert!(held.is_err());
}

#[tokio::test]
async fn picking_one_proposal_many_times_at_once_marks_only_once() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.settle("definition").await;
    let heard = talk.hear("problem", "[제안] 둘").await;

    let picks = join_all((0..8).map(|_| talk.agree("problem", &heard, 1))).await;

    let answers: Vec<Value> = join_all(
        picks
            .into_iter()
            .map(async |pick| pick.json().await.unwrap()),
    )
    .await;
    let marking = answers
        .iter()
        .filter(|answer| !aftermath(answer).1.is_empty());
    assert_eq!(marking.count(), 1);
}

#[tokio::test]
async fn discarding_the_last_agreement_waits_for_a_confirmation_that_is_not_saved_yet() {
    let talk = Talk::new().await;
    talk.agree_in("problem").await;
    let mut confirming = talk.pool.begin().await.unwrap();
    let confirm =
        "UPDATE stages SET confirmed_at = now() WHERE instance_id = $1 AND kind = 'problem'";
    let confirm = sqlx::query(confirm).bind(talk.id);
    confirm.execute(&mut *confirming).await.unwrap();

    let save_later = async {
        sleep(Duration::from_millis(300)).await;
        confirming.commit().await.unwrap();
    };
    let (answer, ()) = join(talk.change_agreement("problem", discard()), save_later).await;

    assert_eq!(aftermath(&answer), (true, vec![]));
    assert_eq!(talk.saved_stage("problem").await, (None, false, None));
}
