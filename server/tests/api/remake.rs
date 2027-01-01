//! 바뀐 앞 단계의 내용으로 프로토타입과 PRD 를 다시 만드는 것.
use qara_server::ai::FailureKind;
use serde_json::json;

use crate::ai_ask::{failing, holding, saying};
use crate::client::assert_refused;
use crate::conversation::{Talk, assert_in_order, notices};
use crate::feedback::{FIXED, failed_as};
use crate::prd::PRD;
use crate::prd_feedback::prd_saying;
use crate::versions::{PAGE, assert_nothing_private};

#[tokio::test]
async fn remakes_the_prototype_as_the_next_version_without_feedback() {
    let talk = Talk::with_first_version().await;
    let before = talk.said("prototype").await;

    let end = talk.make_from(&[FIXED]).await;

    assert_eq!(end, ("done".to_owned(), json!({ "number": 2 })));
    let expected = [(1, PAGE.to_owned(), None), (2, FIXED.to_owned(), None)];
    assert_eq!(talk.saved_versions().await, expected);
    let said = talk.said("prototype").await;
    let [kept @ .., (speaker, told)] = said.as_slice() else {
        panic!("{said:?}");
    };
    assert_eq!(kept, before);
    assert_eq!(speaker, "ai");
    assert!(told.starts_with("버전 2 가 생겼습니다."), "{told}");
}

/// 단계마다 처음에 합의한 `하나` 를 고친 문장.
const REWRITTEN: [[&str; 2]; 3] = [
    ["problem", "날짜를 못 정한다"],
    ["definition", "총무를 돕는다"],
    ["prototype", "표 화면이 있다"],
];

impl Talk {
    /// 합의와 피드백으로 프로토타입의 버전을 셋 만든 뒤, 합의를 모두 고친 데까지 간다.
    async fn rewritten_after_feedback() -> Self {
        let talk = Self::new().await;
        for [kind, _] in REWRITTEN {
            talk.agree_in(kind).await;
        }
        talk.make_from(&[PAGE]).await;
        talk.give_feedback("달력을 키워 주세요", FIXED).await;
        talk.give_feedback("글자도 키워 주세요", LATEST).await;
        for [kind, body] in REWRITTEN {
            talk.change_agreement(kind, json!({ "body": body })).await;
        }
        talk
    }
}

/// 피드백을 두 번 반영한 프로토타입.
const LATEST: &str = "<!DOCTYPE html>\n<html><body>큰 달력과 큰 글자</body></html>";

#[tokio::test]
async fn sends_the_ai_what_is_agreed_now_and_every_feedback_but_no_page() {
    let talk = Talk::rewritten_after_feedback().await;

    talk.make_from(&[PAGE]).await;

    let prompt = &talk.fake.calls().pop().unwrap().prompt;
    assert_in_order(prompt, &REWRITTEN.map(|[_, body]| body));
    let feedback = "- 달력을 키워 주세요\n- 글자도 키워 주세요";
    assert_in_order(prompt, &["표 화면이 있다", feedback]);
    for old in ["- 하나", PAGE, FIXED, LATEST] {
        assert!(!prompt.contains(old), "{old}");
    }
    assert_nothing_private(prompt, &talk.account.email);
}

#[tokio::test]
async fn remaking_a_marked_prototype_clears_its_mark_and_marks_the_later_stage() {
    let talk = Talk::new().await;
    talk.confirm_through_prd().await;
    let (confirmed_at, ..) = talk.saved_stage("prototype").await;
    let prd = talk.saved_stage("prd").await;
    let rewrite = json!({ "body": "총무를 돕는다" });
    talk.change_agreement("definition", rewrite).await;
    assert!(talk.saved_stage("prototype").await.1);

    talk.make_from(&[FIXED]).await;

    assert!(confirmed_at.is_some());
    let cleared = (confirmed_at, false, None);
    assert_eq!(talk.saved_stage("prototype").await, cleared);
    let marked = (prd.0, true, Some("prototype:version".to_owned()));
    assert_eq!(talk.saved_stage("prd").await, marked);
}

impl Talk {
    /// PRD 를 쓴 뒤 프로토타입의 합의를 고쳐, PRD 에 다시 확인이 표시된 데까지 간다. 앞 단계는 모두 확정돼 있다.
    async fn with_marked_prd() -> Self {
        let talk = Self::with_first_prd().await;
        let rewrite = json!({ "body": "달력을 크게 본다" });
        talk.change_agreement("prototype", rewrite).await;
        assert!(talk.saved_stage("prd").await.1);
        talk
    }
}

#[tokio::test]
async fn rewrites_a_marked_prd_as_the_next_version_without_feedback() {
    let talk = Talk::with_marked_prd().await;
    let before = talk.said("prd").await.len();
    let second = prd_saying("달력이 큰");

    let end = talk.write_from(&[&second]).await;

    assert_eq!(end, ("done".to_owned(), json!({ "number": 2 })));
    let expected = [(1, PRD.to_owned(), None), (2, second, None)];
    assert_eq!(talk.saved_prds().await, expected);
    let said = talk.said("prd").await;
    assert_eq!(said.len(), before + 1);
    let (speaker, told) = said.last().unwrap();
    assert_eq!(speaker, "ai");
    assert!(told.starts_with("버전 2 가 생겼습니다."), "{told}");
}

#[tokio::test]
async fn sends_the_ai_the_changed_content_the_latest_prd_and_every_feedback() {
    let talk = Talk::with_first_prd().await;
    let latest = talk.revise_prd_twice().await;
    let rewrite = json!({ "body": "달력을 크게 본다" });
    talk.change_agreement("prototype", rewrite).await;

    talk.write_from(&[PRD]).await;

    let prompt = &talk.fake.calls().pop().unwrap().prompt;
    let feedback = "- 총무가 쓰게 해 주세요\n- 회원도 쓰게 해 주세요";
    assert_in_order(prompt, &["달력을 크게 본다", PAGE, &latest, feedback]);
    assert!(!prompt.contains(PRD));
    assert!(!prompt.contains("이번 피드백"));
}

#[tokio::test]
async fn rewriting_a_confirmed_prd_clears_its_mark_but_undoes_the_confirmation() {
    let talk = Talk::with_marked_prd().await;
    for kind in ["prd", "trd"] {
        talk.put_confirmed(kind).await;
    }
    let trd = talk.saved_stage("trd").await;

    talk.write_from(&[&prd_saying("달력이 큰")]).await;

    assert_eq!(talk.saved_stage("prd").await, (None, false, None));
    let marked = (trd.0, true, Some("prd:version".to_owned()));
    assert_eq!(talk.saved_stage("trd").await, marked);
}

#[tokio::test]
async fn refuses_to_rewrite_while_an_earlier_stage_must_be_confirmed_again() {
    let talk = Talk::with_first_prd().await;
    // 확정한 문제정의를 고치면 프로토타입과 PRD 에 다시 확인이 표시된다.
    let rewrite = json!({ "body": "총무를 돕는다" });
    talk.change_agreement("definition", rewrite).await;
    let marked = talk.saved_stage("prd").await;

    let response = talk.ask_to_make("prd").await;

    assert_refused(response, 409, "not_ready").await;
    assert_eq!(talk.saved_prds().await.len(), 1);
    assert_eq!(talk.saved_stage("prd").await, marked);
}

impl Talk {
    /// 프로토타입의 버전이 있고, 확정한 문제정의를 고쳐 다시 확인이 표시된 데까지 간다.
    async fn with_marked_prototype() -> Self {
        let talk = Self::new().await;
        talk.settle("problem").await;
        talk.settle("definition").await;
        talk.make_from(&[PAGE]).await;
        let rewrite = json!({ "body": "총무를 돕는다" });
        talk.change_agreement("definition", rewrite).await;
        assert!(talk.saved_stage("prototype").await.1);
        talk
    }

    /// 이 단계를 다시 만들 때 AI 가 `latest` 와 같은 답, 잘린 답, 실패를 차례로 주면,
    /// 모두 버전도 말도 남기지 않고 다시 확인을 그대로 둔다.
    async fn assert_failures_change_nothing(&self, kind: &str, latest: &str) {
        let before = (self.saved_stage(kind).await, self.said(kind).await);
        let limited = failing(&[latest], FailureKind::RateLimited.into());
        let scripts = [
            (saying(&[latest]), "unchanged"),
            (saying(&["잘린 답"]), "bad_format"),
            (limited, "rate_limited"),
        ];
        for (script, failure) in scripts {
            self.fake.set_scripts(vec![script]);
            let end = notices(self.ask_to_make(kind).await).await.pop();
            assert_eq!(end, Some(failed_as(failure)));
            let after = (self.saved_stage(kind).await, self.said(kind).await);
            assert_eq!(after, before);
        }
    }
}

#[tokio::test]
async fn a_failed_remake_of_the_prototype_keeps_the_mark() {
    let talk = Talk::with_marked_prototype().await;

    talk.assert_failures_change_nothing("prototype", PAGE).await;

    assert_eq!(talk.saved_versions().await.len(), 1);
}

#[tokio::test]
async fn a_failed_rewrite_of_the_prd_keeps_the_mark() {
    let talk = Talk::with_marked_prd().await;

    talk.assert_failures_change_nothing("prd", PRD).await;

    assert_eq!(talk.saved_prds().await.len(), 1);
}

impl Talk {
    /// 이 단계를 다시 만드는 도중에 한 번 더 만들거나 피드백을 보내면 거절되고, 다시 만들기는 끝까지 간다.
    async fn assert_remakes_one_at_a_time(&self, kind: &str, answer: &str) {
        let before = self.said(kind).await.len();
        self.fake.set_scripts(vec![holding(&[answer])]);
        let mut remaking = self.ask_to_make(kind).await;
        assert!(remaking.chunk().await.unwrap().is_some());

        assert_refused(self.ask_to_make(kind).await, 409, "busy").await;
        let feedback = json!({ "feedback": "줄여 주세요" });
        let feedback = self.ask_to_revise(kind, feedback).await;
        assert_refused(feedback, 409, "busy").await;

        self.fake.release();
        let end = notices(remaking).await.pop();
        assert_eq!(end, Some(("done".to_owned(), json!({ "number": 2 }))));
        assert_eq!(self.said(kind).await.len(), before + 1);
    }
}

#[tokio::test]
async fn nothing_else_is_made_while_a_stage_is_being_remade() {
    let talk = Talk::with_marked_prd().await;

    talk.assert_remakes_one_at_a_time("prd", &prd_saying("달력이 큰"))
        .await;
    talk.assert_remakes_one_at_a_time("prototype", FIXED).await;

    assert_eq!(talk.saved_prds().await.len(), 2);
    assert_eq!(talk.saved_versions().await.len(), 2);
}

impl Talk {
    /// 이 단계를 다시 만드는 도중에 문제인식의 합의를 고치고, 끝까지 만든 뒤 이 단계에 남은 다시 확인의 이유.
    async fn reason_after_change_while_remaking(&self, kind: &str, answer: &str) -> Option<String> {
        self.fake.set_scripts(vec![holding(&[answer])]);
        let mut remaking = self.ask_to_make(kind).await;
        assert!(remaking.chunk().await.unwrap().is_some());
        let rewrite = json!({ "body": "만드는 사이에 고친 문장" });
        self.change_agreement("problem", rewrite).await;
        self.fake.release();
        let end = notices(remaking).await.pop();
        assert_eq!(end, Some(("done".to_owned(), json!({ "number": 2 }))));
        let (_, needs_recheck, reason) = self.saved_stage(kind).await;
        assert_eq!(needs_recheck, reason.is_some());
        reason
    }
}

#[tokio::test]
async fn the_mark_stays_when_an_earlier_stage_changes_while_remaking() {
    let marked = Some("problem:agreement".to_owned());

    let talk = Talk::with_marked_prototype().await;
    let reason = talk.reason_after_change_while_remaking("prototype", FIXED);
    assert_eq!(reason.await, marked);

    let talk = Talk::with_marked_prd().await;
    let second = prd_saying("달력이 큰");
    let reason = talk.reason_after_change_while_remaking("prd", &second);
    assert_eq!(reason.await, marked);
}
