//! 피드백으로 PRD 전체를 다시 쓰는 것.
use qara_server::ai::FailureKind;
use serde_json::{Value, json};

use crate::ai_ask::{failing, saying};
use crate::client::assert_refused;
use crate::conversation::{Talk, assert_in_order, notices};
use crate::feedback::failed_as;
use crate::prd::PRD;
use crate::versions::PAGE;

/// 이 결론으로 바꾼 온전한 PRD.
pub fn prd_saying(conclusion: &str) -> String {
    PRD.replacen("모임 날짜를 한 화면에서 정하는", conclusion, 1)
}

impl Talk {
    /// AI 가 이렇게 답할 때 PRD 에 피드백을 보내고, 마지막 알림을 돌려준다.
    pub async fn revise_prd(&self, feedback: &str, answer: &str) -> (String, Value) {
        self.fake.set_scripts(vec![saying(&[answer])]);
        let wanted = json!({ "feedback": feedback });
        let response = self.ask_to_revise("prd", wanted).await;
        notices(response).await.pop().unwrap()
    }

    /// PRD 의 버전 1 이 있는 데까지 간다.
    pub async fn with_first_prd() -> Self {
        let talk = Self::ready_for_prd().await;
        assert_eq!(talk.write_from(&[PRD]).await.0, "done");
        talk
    }

    /// PRD 의 버전 1 을 쓰고 확정한 데까지 간다.
    pub async fn with_confirmed_prd() -> Self {
        let talk = Self::with_first_prd().await;
        assert_eq!(talk.confirm("prd").await.status(), 200);
        talk
    }
}

#[tokio::test]
async fn feedback_rewrites_the_whole_prd_as_the_next_version() {
    let talk = Talk::with_first_prd().await;
    let prototypes = talk.saved_versions().await;
    let second = prd_saying("총무가 쓰는");

    let end = talk.revise_prd(" 총무가 쓰게 해 주세요\n", &second).await;

    assert_eq!(end, ("done".to_owned(), json!({ "number": 2 })));
    let feedback = Some("총무가 쓰게 해 주세요".to_owned());
    let expected = [(1, PRD.to_owned(), None), (2, second, feedback)];
    assert_eq!(talk.saved_prds().await, expected);
    assert_eq!(talk.saved_versions().await, prototypes);
}

#[tokio::test]
async fn the_feedback_and_a_request_to_review_stay_in_the_conversation() {
    let talk = Talk::with_first_prd().await;

    let second = prd_saying("총무가 쓰는");
    talk.revise_prd("총무가 쓰게 해 주세요", &second).await;

    let said = talk.said("prd").await;
    let [_, mine, ai] = said.as_slice() else {
        panic!("{said:?}");
    };
    let feedback = "총무가 쓰게 해 주세요".to_owned();
    assert_eq!(mine, &("person".to_owned(), feedback));
    assert_eq!(ai.0, "ai");
    assert_in_order(&ai.1, &["버전 2", "출력", "검토해"]);
    let messages = talk.read("prd").await["messages"].clone();
    assert_eq!(messages[2]["proposals"], json!([]));
}

impl Talk {
    /// 피드백 둘로 PRD 를 두 번 고쳐 쓴다. 마지막으로 쓴 PRD 를 돌려준다.
    pub async fn revise_prd_twice(&self) -> String {
        self.revise_prd("총무가 쓰게 해 주세요", &prd_saying("총무가 쓰는"))
            .await;
        let third = prd_saying("총무와 회원이 쓰는");
        self.revise_prd("회원도 쓰게 해 주세요", &third).await;
        third
    }
}

#[tokio::test]
async fn sends_the_ai_the_latest_prd_every_feedback_and_what_is_settled_now() {
    let talk = Talk::with_first_prd().await;
    let latest = talk.revise_prd_twice().await;
    let rewrite = json!({ "body": "달력을 크게 본다" });
    talk.change_agreement("prototype", rewrite).await;
    // 버전이 되지 못한 말은 반영된 적이 없다.
    talk.revise_prd("반영되지 못한 말", "잘린 답").await;

    talk.revise_prd("결제도 넣어 주세요", PRD).await;

    let prompt = &talk.fake.calls().pop().unwrap().prompt;
    let sent = [
        "달력을 크게 본다",
        PAGE,
        &latest,
        "- 총무가 쓰게 해 주세요\n- 회원도 쓰게 해 주세요",
        "결제도 넣어 주세요",
    ];
    assert_in_order(prompt, &sent);
    for old in [PRD, "반영되지 못한 말"] {
        assert!(!prompt.contains(old), "{old}");
    }
}

impl Talk {
    /// PRD 의 버전은 1 하나뿐이고, 대화는 이 피드백으로 끝난다.
    async fn assert_prd_only_heard(&self, feedback: &str) {
        assert_eq!(self.saved_prds().await, [(1, PRD.to_owned(), None)]);
        let last = self.said("prd").await.pop().unwrap();
        assert_eq!(last, ("person".to_owned(), feedback.to_owned()));
    }
}

#[tokio::test]
async fn a_failed_rewrite_keeps_the_feedback_and_the_confirmation() {
    let talk = Talk::with_confirmed_prd().await;
    let confirmed = talk.saved_stage("prd").await;
    let (without_last, _) = PRD.split_at(PRD.find("## 확인이").unwrap());

    let end = talk.revise_prd("줄여 주세요", without_last).await;
    assert_eq!(end, failed_as("bad_format"));
    talk.assert_prd_only_heard("줄여 주세요").await;

    let same = format!("```markdown\n{PRD}\n```");
    let end = talk.revise_prd("더 줄여 주세요", &same).await;
    assert_eq!(end, failed_as("unchanged"));
    talk.assert_prd_only_heard("더 줄여 주세요").await;

    let script = failing(&[PRD], FailureKind::RateLimited.into());
    talk.fake.set_scripts(vec![script]);
    let retry = talk.ask_to_revise("prd", json!({ "retry": true })).await;
    let end = notices(retry).await.pop();
    assert_eq!(end, Some(failed_as("rate_limited")));
    talk.assert_prd_only_heard("더 줄여 주세요").await;
    assert_eq!(talk.saved_stage("prd").await, confirmed);
}

#[tokio::test]
async fn a_new_version_undoes_the_confirmation_and_marks_the_later_stages() {
    let talk = Talk::with_confirmed_prd().await;
    talk.put_confirmed("trd").await;
    let trd = talk.saved_stage("trd").await;

    talk.revise_prd("줄여 주세요", &prd_saying("짧은")).await;

    assert_eq!(talk.saved_stage("prd").await, (None, false, None));
    let marked = (trd.0, true, Some("prd:version".to_owned()));
    assert_eq!(talk.saved_stage("trd").await, marked);
}

#[tokio::test]
async fn a_rewrite_from_feedback_keeps_the_mark_on_the_prd() {
    let talk = Talk::with_first_prd().await;
    let rewrite = json!({ "body": "달력을 크게 본다" });
    talk.change_agreement("prototype", rewrite).await;
    let marked = talk.saved_stage("prd").await;
    assert_eq!(marked.2.as_deref(), Some("prototype:agreement"));

    talk.revise_prd("줄여 주세요", &prd_saying("짧은")).await;

    assert_eq!(talk.saved_prds().await.len(), 2);
    assert_eq!(talk.saved_stage("prd").await, marked);
}

#[tokio::test]
async fn feedback_stays_when_an_earlier_stage_must_be_confirmed_again() {
    let talk = Talk::with_first_prd().await;
    // 확정한 문제정의를 고치면 프로토타입에 다시 확인이 표시된다.
    let rewrite = json!({ "body": "고친 문장" });
    talk.change_agreement("definition", rewrite).await;
    assert!(talk.saved_stage("prototype").await.1);
    let calls = talk.fake.calls().len();

    let wanted = json!({ "feedback": "줄여 주세요" });
    let response = talk.ask_to_revise("prd", wanted).await;

    assert_refused(response, 409, "not_ready").await;
    talk.assert_prd_only_heard("줄여 주세요").await;
    assert_eq!(talk.fake.calls().len(), calls);
}

#[tokio::test]
async fn feedback_sent_while_the_prd_is_being_rewritten_is_refused() {
    let talk = Talk::with_first_prd().await;
    let wanted = |feedback: &str| json!({ "feedback": feedback });
    let shorter = prd_saying("짧은");
    let first = talk.hold_making("prd", wanted("먼저"), &shorter).await;

    let second = talk.ask_to_revise("prd", wanted("나중")).await;

    assert_refused(second, 409, "busy").await;
    talk.assert_prd_only_heard("먼저").await;
    talk.fake.release();
    assert_eq!(notices(first).await.pop().unwrap().0, "done");
    assert_eq!(talk.saved_prds().await.len(), 2);
}

#[tokio::test]
async fn feedback_on_the_prototype_adds_no_version_to_the_prd() {
    let talk = Talk::with_first_prd().await;
    let bigger = PAGE.replace("달력", "큰 달력");

    talk.give_feedback("달력을 키워 주세요", &bigger).await;

    assert_eq!(talk.saved_versions().await.len(), 2);
    assert_eq!(talk.saved_prds().await.len(), 1);
}

#[tokio::test]
async fn refuses_feedback_while_there_is_no_prd() {
    let talk = Talk::ready_for_prd().await;

    let wanted = json!({ "feedback": "줄여 주세요" });
    let response = talk.ask_to_revise("prd", wanted).await;

    assert_refused(response, 409, "no_versions").await;
    assert!(talk.said("prd").await.is_empty());
}
