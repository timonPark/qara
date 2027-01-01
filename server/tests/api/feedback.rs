//! 피드백으로 프로토타입의 새 버전을 만드는 것.
use qara_server::ai::FailureKind;
use reqwest::{Method as Http, Response};
use serde_json::{Value, json};

use crate::ai_ask::{failing, holding, saying};
use crate::client::assert_refused;
use crate::conversation::{Talk, assert_in_order, notices};
use crate::versions::{PAGE, assert_nothing_private};

/// 고친 프로토타입.
pub const FIXED: &str = "<!DOCTYPE html>\n<html><body>큰 달력</body></html>";

impl Talk {
    /// 이것으로 프로토타입의 새 버전을 만들어 달라고 한다.
    async fn ask_to_remake(&self, wanted: Value) -> Response {
        self.ask_to_revise("prototype", wanted).await
    }

    /// 이것으로 이 단계의 새 버전을 만들어 달라고 한다.
    pub async fn ask_to_revise(&self, kind: &str, wanted: Value) -> Response {
        let path = self.path(kind, "versions");
        self.account.send(Http::POST, &path, wanted).await
    }

    /// AI 가 이렇게 답할 때 피드백을 보내고, 마지막 알림을 돌려준다.
    pub async fn give_feedback(&self, feedback: &str, answer: &str) -> (String, Value) {
        self.fake.set_scripts(vec![saying(&[answer])]);
        let response = self.ask_to_remake(json!({ "feedback": feedback })).await;
        notices(response).await.pop().unwrap()
    }

    /// 버전 1 이 있는 프로토타입 단계까지 간다.
    pub async fn with_first_version() -> Self {
        let talk = Self::new().await;
        talk.agree_in("definition").await;
        assert_eq!(talk.make_from(&[PAGE]).await.0, "done");
        talk
    }
}

#[tokio::test]
async fn feedback_makes_the_next_version_and_leaves_the_earlier_ones() {
    let talk = Talk::with_first_version().await;

    let end = talk.give_feedback(" 달력을 키워 주세요\n", FIXED).await;

    assert_eq!(end, ("done".to_owned(), json!({ "number": 2 })));
    let feedback = Some("달력을 키워 주세요".to_owned());
    let expected = [(1, PAGE.to_owned(), None), (2, FIXED.to_owned(), feedback)];
    assert_eq!(talk.saved_versions().await, expected);
}

#[tokio::test]
async fn the_feedback_and_one_line_of_the_ai_stay_in_the_conversation() {
    let talk = Talk::with_first_version().await;

    talk.give_feedback(" 달력을 키워 주세요\n", FIXED).await;

    let said = talk.said("prototype").await;
    let [_, mine, ai] = said.as_slice() else {
        panic!("{said:?}");
    };
    assert_eq!(
        mine,
        &("person".to_owned(), "달력을 키워 주세요".to_owned())
    );
    assert_eq!(ai.0, "ai");
    assert_in_order(&ai.1, &["버전 2 가 생겼습니다", "열어 보고", "고칠 점"]);
}

impl Talk {
    /// 두 단계에 합의를 남기고 버전을 둘 만든 뒤, 합의를 모두 고친 데까지 간다.
    async fn rewritten_after_two_versions() -> Self {
        let talk = Self::new().await;
        talk.agree_in("definition").await;
        talk.agree_in("prototype").await;
        talk.make_from(&[PAGE]).await;
        talk.give_feedback("달력을 키워 주세요", FIXED).await;
        for (kind, body) in [
            ("definition", "총무를 돕는다"),
            ("prototype", "표 화면이 있다"),
        ] {
            talk.change_agreement(kind, json!({ "body": body })).await;
        }
        talk
    }
}

#[tokio::test]
async fn sends_the_ai_the_latest_version_the_feedback_and_what_is_agreed_now() {
    let talk = Talk::rewritten_after_two_versions().await;

    talk.give_feedback("글자도 키워 주세요", PAGE).await;

    let prompt = &talk.fake.calls().pop().unwrap().prompt;
    let sent = [
        "총무를 돕는다",
        "표 화면이 있다",
        FIXED,
        "글자도 키워 주세요",
    ];
    assert_in_order(prompt, &sent);
    for old in ["- 하나", PAGE, "달력을 키워 주세요"] {
        assert!(!prompt.contains(old), "{old}");
    }
}

#[tokio::test]
async fn sends_the_ai_nothing_private_with_the_feedback() {
    let talk = Talk::new().await;
    talk.agree_and_discard("definition", "표로 본다", "버린 지도")
        .await;
    talk.agree_and_discard("prototype", "달력으로 고른다", "버린 목록")
        .await;
    talk.save_api_key().await;
    talk.make_from(&[PAGE]).await;

    talk.give_feedback("키워 주세요", FIXED).await;

    let prompt = &talk.fake.calls().pop().unwrap().prompt;
    assert_in_order(prompt, &["표로 본다", "달력으로 고른다", "키워 주세요"]);
    assert_nothing_private(prompt, &talk.account.email);
}

#[tokio::test]
async fn what_was_said_before_the_first_version_is_never_feedback() {
    let talk = Talk::new().await;
    talk.agree_in("definition").await;
    talk.fake
        .set_scripts(vec![failing(&[], FailureKind::Other.into())]);
    let unanswered = notices(talk.send("prototype", "첫 버전 전의 말").await).await;
    assert_eq!(unanswered.last().unwrap().0, "failed");

    talk.make_from(&[PAGE]).await;

    let retry = talk.ask_to_remake(json!({ "retry": true })).await;
    assert_refused(retry, 409, "nothing_to_answer").await;
    talk.give_feedback("키워 주세요", FIXED).await;
    let feedback = talk.saved_versions().await.into_iter().map(|made| made.2);
    let only_the_later = [None, Some("키워 주세요".to_owned())];
    assert_eq!(feedback.collect::<Vec<_>>(), only_the_later);
}

#[tokio::test]
async fn refuses_feedback_without_words() {
    let talk = Talk::with_first_version().await;
    let said = talk.said("prototype").await;
    let calls = talk.fake.calls().len();

    for feedback in ["", " \n\t"] {
        let response = talk.ask_to_remake(json!({ "feedback": feedback })).await;
        assert_refused(response, 400, "feedback_missing").await;
    }

    assert_eq!(talk.said("prototype").await, said);
    assert_eq!(talk.fake.calls().len(), calls);
}

#[tokio::test]
async fn refuses_feedback_when_there_is_no_version() {
    let talk = Talk::new().await;
    talk.agree_in("definition").await;

    let response = talk
        .ask_to_remake(json!({ "feedback": "키워 주세요" }))
        .await;

    assert_refused(response, 409, "no_versions").await;
    assert!(talk.saved_versions().await.is_empty());
    assert!(talk.said("prototype").await.is_empty());
}

/// 이 종류의 실패로 끝난 알림.
pub fn failed_as(kind: &str) -> (String, Value) {
    let failure = json!({ "kind": kind, "detail": null });
    ("failed".to_owned(), failure)
}

impl Talk {
    /// 버전은 1 하나뿐이고, 대화는 이 피드백으로 끝난다.
    async fn assert_only_heard(&self, feedback: &str) {
        assert_eq!(self.saved_versions().await, [(1, PAGE.to_owned(), None)]);
        let last = self.said("prototype").await.pop().unwrap();
        assert_eq!(last, ("person".to_owned(), feedback.to_owned()));
    }
}

#[tokio::test]
async fn a_failed_feedback_stays_without_a_version_and_can_be_sent_again() {
    let talk = Talk::with_first_version().await;

    let end = talk.give_feedback("키워 주세요", "<html><body>잘린").await;
    assert_eq!(end, failed_as("bad_format"));
    talk.assert_only_heard("키워 주세요").await;

    let script = failing(&[FIXED], FailureKind::RateLimited.into());
    talk.fake.set_scripts(vec![script]);
    let wanted = json!({ "feedback": "키워 주세요" });
    let end = notices(talk.ask_to_remake(wanted).await).await.pop();
    assert_eq!(end, Some(failed_as("rate_limited")));
    talk.assert_only_heard("키워 주세요").await;

    let end = talk.give_feedback("키워 주세요", FIXED).await;
    assert_eq!(end, ("done".to_owned(), json!({ "number": 2 })));
}

#[tokio::test]
async fn an_answer_that_changes_nothing_is_not_a_version() {
    let talk = Talk::with_first_version().await;
    let same = format!("고쳤습니다.\n{PAGE}\n");

    let end = talk.give_feedback("키워 주세요", &same).await;

    assert_eq!(end, failed_as("unchanged"));
    talk.assert_only_heard("키워 주세요").await;
}

#[tokio::test]
async fn feedback_stays_even_when_the_definition_has_nothing_agreed() {
    let talk = Talk::with_first_version().await;
    let discard = json!({ "state": "discarded" });
    talk.change_agreement("definition", discard).await;
    let calls = talk.fake.calls().len();

    let response = talk
        .ask_to_remake(json!({ "feedback": "키워 주세요" }))
        .await;

    assert_refused(response, 409, "not_ready").await;
    talk.assert_only_heard("키워 주세요").await;
    assert_eq!(talk.fake.calls().len(), calls);
}

#[tokio::test]
async fn feedback_sent_while_another_is_being_applied_is_refused_and_not_kept() {
    let talk = Talk::with_first_version().await;
    talk.fake.set_scripts(vec![holding(&[FIXED])]);
    let wanted = |feedback: &str| json!({ "feedback": feedback });
    let mut first = talk.ask_to_remake(wanted("먼저")).await;
    assert!(first.chunk().await.unwrap().is_some());

    let second = talk.ask_to_remake(wanted("나중")).await;

    assert_refused(second, 409, "busy").await;
    talk.assert_only_heard("먼저").await;
    talk.fake.release();
    assert_eq!(notices(first).await.pop().unwrap().0, "done");
    assert_eq!(talk.saved_versions().await.len(), 2);
}

#[tokio::test]
async fn retrying_uses_the_last_feedback_without_saying_it_again() {
    let talk = Talk::with_first_version().await;
    talk.give_feedback("키워 주세요", "잘린 답").await;
    let said = talk.said("prototype").await;
    talk.fake.set_scripts(vec![saying(&[FIXED])]);

    let response = talk.ask_to_remake(json!({ "retry": true })).await;

    let end = notices(response).await.pop().unwrap();
    assert_eq!(end, ("done".to_owned(), json!({ "number": 2 })));
    let made = (2, FIXED.to_owned(), Some("키워 주세요".to_owned()));
    assert_eq!(talk.saved_versions().await[1], made);
    let now = talk.said("prototype").await;
    assert_eq!(now[..now.len() - 1], said);
    let prompt = &talk.fake.calls().pop().unwrap().prompt;
    assert_in_order(prompt, &[PAGE, "키워 주세요"]);
}

#[tokio::test]
async fn refuses_to_retry_when_no_feedback_is_waiting() {
    let talk = Talk::new().await;
    talk.agree_in("definition").await;
    let retry = || talk.ask_to_remake(json!({ "retry": true }));
    assert_refused(retry().await, 409, "no_versions").await;
    talk.make_from(&[PAGE]).await;

    assert_refused(retry().await, 409, "nothing_to_answer").await;

    assert_eq!(talk.saved_versions().await.len(), 1);
}

#[tokio::test]
async fn refuses_a_request_that_names_more_than_one_basis() {
    let talk = Talk::with_first_version().await;
    let mixed = [
        json!({ "retry": true, "feedback": "키워 주세요" }),
        json!({ "first": true, "feedback": "키워 주세요" }),
        json!({ "first": true, "retry": true }),
    ];

    for wanted in mixed {
        let response = talk.ask_to_remake(wanted).await;
        assert_refused(response, 422, "invalid_request").await;
    }

    assert_eq!(talk.saved_versions().await.len(), 1);
}

impl Talk {
    /// 세 단계를 확정하고 PRD 에도 확정을 넣는다.
    pub async fn confirm_through_prd(&self) {
        self.settle("problem").await;
        self.settle("definition").await;
        self.make_from(&[PAGE]).await;
        assert_eq!(self.confirm("prototype").await.status(), 200);
        self.put_confirmed("prd").await;
    }
}

#[tokio::test]
async fn a_new_version_of_a_confirmed_prototype_marks_only_the_later_stage() {
    let talk = Talk::new().await;
    talk.confirm_through_prd().await;
    let prototype = talk.saved_stage("prototype").await;
    let prd = talk.saved_stage("prd").await;

    talk.give_feedback("키워 주세요", "잘린 답").await;
    assert_eq!(talk.saved_stage("prd").await, prd);

    talk.give_feedback("키워 주세요", FIXED).await;
    assert_eq!(talk.saved_stage("prototype").await, prototype);
    let marked = (prd.0, true, Some("prototype:version".to_owned()));
    assert_eq!(talk.saved_stage("prd").await, marked);
}

#[tokio::test]
async fn a_version_made_from_feedback_keeps_the_mark_on_its_own_stage() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.settle("definition").await;
    talk.make_from(&[PAGE]).await;
    let rewrite = json!({ "body": "고친 문장" });
    talk.change_agreement("definition", rewrite).await;
    let marked = talk.saved_stage("prototype").await;
    assert_eq!(marked.2.as_deref(), Some("definition:agreement"));

    talk.give_feedback("키워 주세요", FIXED).await;

    assert_eq!(talk.saved_versions().await.len(), 2);
    assert_eq!(talk.saved_stage("prototype").await, marked);
}

#[tokio::test]
async fn the_ai_does_not_just_talk_once_there_is_a_version() {
    let talk = Talk::with_first_version().await;
    talk.give_feedback("키워 주세요", "잘린 답").await;
    let said = talk.said("prototype").await;
    let calls = talk.fake.calls().len();

    let sent = talk.send("prototype", "그냥 하는 말").await;
    assert_refused(sent, 409, "has_versions").await;
    let asked = talk.ask_again("prototype").await;
    assert_refused(asked, 409, "has_versions").await;

    assert_eq!(talk.said("prototype").await, said);
    assert_eq!(talk.fake.calls().len(), calls);
}

#[tokio::test]
async fn takes_feedback_of_any_length() {
    let talk = Talk::with_first_version().await;
    let long = "가".repeat(1_000_000);

    let end = talk.give_feedback(&long, FIXED).await;

    assert_eq!(end.0, "done");
    assert_eq!(talk.saved_versions().await[1].2.as_ref(), Some(&long));
}
