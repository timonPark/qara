use futures_util::future::join_all;
use qara_server::ai::{FailureKind, Stage};
use reqwest::{Method as Http, Response};
use serde_json::{Value, json};

use crate::account::Account;
use crate::ai_ask::{failing, holding, saying};
use crate::ai_connections::API_KEY;
use crate::client::assert_refused;
use crate::conversation::{Talk, assert_in_order, notices, wait_until_stopped};
use crate::instances::create;

/// 온전한 프로토타입 하나.
const PAGE: &str = "<!DOCTYPE html>\n<html><body>달력</body></html>";

/// 온전한 PRD 하나.
const PRD: &str = "# 독서 모임 PRD

모임 날짜를 한 화면에서 정하는 웹앱을 만든다.

## 배경과 문제

날짜를 못 정한다.

## 대상과 목표

모임장을 돕는다.

## MVP 범위

- 달력

## 사용자 흐름

1. 날짜를 고른다

## 기능 요구사항

| 기능 | 설명 |
|---|---|
| 달력 | 날짜를 **고른다** |

## 이번에 하지 않는 것

- 결제

## 완료 조건

- 날짜가 정해진다

## 확인이 필요한 것

- 몇 명까지인가";

/// 저장된 버전 한 줄. 번호, 내용, 피드백.
type SavedVersion = (i32, String, Option<String>);

impl Talk {
    /// 앞의 세 단계를 확정한 인스턴스까지 준비한다.
    async fn ready_for_prd() -> Self {
        let talk = Self::new().await;
        talk.settle("problem").await;
        talk.settle("definition").await;
        talk.agree_in("prototype").await;
        talk.fake.set_scripts(vec![saying(&[PAGE])]);
        notices(talk.ask_to_make("prototype").await).await;
        assert_eq!(talk.confirm("prototype").await.status(), 200);
        talk
    }

    /// AI 가 이렇게 답할 때 PRD 를 쓰고, 마지막 알림을 돌려준다.
    async fn write_from(&self, answer: &[&str]) -> (String, Value) {
        self.fake.set_scripts(vec![saying(answer)]);
        let all = notices(self.ask_to_make("prd").await).await;
        all.last().unwrap().clone()
    }

    /// DB 에 저장된 PRD 의 버전들.
    async fn saved_prds(&self) -> Vec<SavedVersion> {
        let select = "SELECT number, versions.body, feedback
                      FROM versions JOIN stages ON stages.id = stage_id
                      WHERE instance_id = $1 AND kind = 'prd' ORDER BY number";
        let select = sqlx::query_as(select).bind(self.id);
        select.fetch_all(&self.pool).await.unwrap()
    }
}

#[tokio::test]
async fn writes_the_first_prd_once_the_earlier_stages_are_confirmed() {
    let talk = Talk::ready_for_prd().await;

    let (head, tail) = PRD.split_at(PRD.find("## MVP").unwrap());
    let end = talk.write_from(&[head, tail]).await;

    assert_eq!(end, ("done".to_owned(), json!({ "number": 1 })));
    assert_eq!(talk.saved_prds().await, [(1, PRD.to_owned(), None)]);
}

#[tokio::test]
async fn refuses_to_write_while_an_earlier_stage_is_not_confirmed() {
    let talk = Talk::ready_for_prd().await;
    // 확정한 문제정의를 고치면 프로토타입에 다시 확인이 표시된다.
    let rewrite = json!({ "body": "고친 문장" });
    talk.change_agreement("definition", rewrite).await;
    let calls = talk.fake.calls().len();

    assert_refused(talk.ask_to_make("prd").await, 409, "not_ready").await;

    let fresh = Talk::new().await;
    assert_refused(fresh.ask_to_make("prd").await, 409, "not_ready").await;
    assert!(talk.saved_prds().await.is_empty());
    assert_eq!(talk.fake.calls().len(), calls);
}

/// 단계마다 남기는 합의와 버리는 합의.
const SETTLED: [[&str; 3]; 3] = [
    ["problem", "날짜를 못 정한다", "버린 불편"],
    ["definition", "모임장을 돕는다", "버린 대상"],
    ["prototype", "달력 화면이 있다", "버린 화면"],
];

impl Talk {
    /// 프로토타입에 피드백으로 만든 다음 버전을 넣는다. 피드백을 받는 길을 대신한다.
    async fn put_prototype(&self, number: i32, body: &str, feedback: &str) {
        let insert = "INSERT INTO versions (stage_id, number, body, feedback)
                      SELECT id, $2, $3, $4 FROM stages
                      WHERE instance_id = $1 AND kind = 'prototype'";
        let insert = sqlx::query(insert).bind(self.id).bind(number);
        let insert = insert.bind(body).bind(feedback);
        insert.execute(&self.pool).await.unwrap();
    }

    /// 같은 계정의 다른 인스턴스에 합의를 하나 남긴다.
    async fn agree_in_another_instance(&self) {
        let id = create(&self.account, "다른 앱").await["id"]
            .as_i64()
            .unwrap();
        let insert = "INSERT INTO agreements (stage_id, body, state, message_id, proposal_no)
                      SELECT stages.id, '남의 합의', 'agreed', messages.id, 1
                      FROM stages JOIN messages ON messages.stage_id = stages.id
                      WHERE instance_id = $1 LIMIT 1";
        let insert = sqlx::query(insert).bind(id);
        assert_eq!(insert.execute(&self.pool).await.unwrap().rows_affected(), 1);
    }
}

impl Talk {
    /// 앞의 세 단계에 합의와 버린 합의, 프로토타입의 두 버전이 있는 데까지 준비한다.
    async fn settle_everything(&self) {
        for [kind, kept, dropped] in SETTLED {
            self.agree_and_discard(kind, kept, dropped).await;
            self.put_confirmed(kind).await;
        }
        let old = "<html>옛 화면</html>";
        self.put_prototype(1, old, "글자를 키워 주세요").await;
        self.put_prototype(2, PAGE, "색을 바꿔 주세요").await;
    }
}

#[tokio::test]
async fn sends_the_ai_everything_settled_and_nothing_private() {
    let talk = Talk::new().await;
    talk.settle_everything().await;
    talk.agree_in_another_instance().await;
    talk.save_api_key().await;

    talk.write_from(&[PRD]).await;

    let call = talk.fake.calls().pop().unwrap();
    assert_eq!(call.stage, Some(Stage::Prd));
    assert_in_order(&call.prompt, &["# 독서 모임 PRD", "확인이 필요한 것"]);
    for [_, kept, dropped] in SETTLED {
        assert_in_order(&call.prompt, &["합의한 것", kept, "버린 합의", dropped]);
    }
    assert_in_order(&call.prompt, &[PAGE, "글자를 키워", "색을 바꿔"]);
    assert_nothing_private(&call.prompt, &talk.account.email);
}

/// 옛 버전, 다른 인스턴스의 것, 계정의 것, 합의가 되지 않은 말이 글에 없다.
fn assert_nothing_private(prompt: &str, email: &str) {
    let held_back = [
        "옛 화면",
        "남의 합의",
        API_KEY,
        email,
        "불편한 점",
        "<person>",
    ];
    for one in held_back {
        assert!(!prompt.contains(one), "{one}");
    }
}

#[tokio::test]
async fn keeps_only_the_prd_inside_a_code_fence() {
    // 안에 든 코드 묶음은 PRD 의 것이다.
    let with_code = format!("{PRD}\n\n```\n예시\n```");
    let fences = [
        ["```markdown\n", "\n```"],
        ["\n````\n", "\n````\n"],
        ["~~~md\n\n", "\n~~~"],
        ["", "\n```\n"],
        ["", "\n"],
    ];
    let cases = fences
        .iter()
        .flat_map(|fence| [(fence, PRD), (fence, &with_code)]);
    join_all(cases.map(|(fence, prd)| assert_keeps(fence, prd))).await;
}

/// 앞뒤에 이것이 붙은 답에서 PRD 만 저장된다.
async fn assert_keeps([before, after]: &[&str; 2], prd: &str) {
    let talk = Talk::ready_for_prd().await;

    let end = talk.write_from(&[before, prd, after]).await;

    assert_eq!(end.0, "done", "{before}{after}");
    assert_eq!(talk.saved_prds().await, [(1, prd.to_owned(), None)]);
}

/// PRD 로 쓸 수 없는 답들.
fn broken_answers() -> [String; 12] {
    let conclusion = "모임 날짜를 한 화면에서 정하는 웹앱을 만든다.";
    let (whole, last) = PRD.split_at(PRD.find("## 확인이").unwrap());
    let with = |from: &str, to: &str| PRD.replacen(from, to, 1);
    [
        whole.to_owned(),
        // 코드 묶음 안의 제목은 절이 아니다.
        format!("{whole}```\n{last}\n```"),
        format!("PRD 입니다.\n{PRD}"),
        with("# 독서 모임 PRD", "#"),
        with("# 독서", "## 독서"),
        with(conclusion, ""),
        with(conclusion, "- 웹앱"),
        // 밑줄이 바로 이어지면 문단이 아니라 제목이 된다.
        with(conclusion, "웹앱을 만든다.\n---"),
        String::new(),
        "```markdown\n```".to_owned(),
        // 울타리 뒤에 말이 붙었다. 그대로 저장하면 그 말이 PRD 에 남는다.
        format!("```markdown\n{PRD}\n```\n\n검토해 주세요."),
        // 들여 쓴 줄은 문단이 아니라 코드 묶음이다.
        with(conclusion, &format!("    {conclusion}")),
    ]
}

#[tokio::test]
async fn writes_no_version_from_an_answer_that_is_not_a_whole_prd() {
    let talk = Talk::ready_for_prd().await;

    for answer in broken_answers() {
        let end = talk.write_from(&[&answer]).await;
        let failed = json!({ "kind": "bad_format", "detail": null });
        assert_eq!(end, ("failed".to_owned(), failed), "{answer}");
    }

    assert!(talk.saved_prds().await.is_empty());
    assert!(talk.said("prd").await.is_empty());
    assert_eq!(talk.write_from(&[PRD]).await.0, "done");
}

#[tokio::test]
async fn a_rule_right_below_the_conclusion_is_not_an_underline() {
    let conclusion = "모임 날짜를 한 화면에서 정하는 웹앱을 만든다.";
    let with_rule = PRD.replacen(conclusion, &format!("{conclusion}\n***"), 1);

    assert_keeps(&["", ""], &with_rule).await;
}

#[tokio::test]
async fn the_ai_asks_for_a_review_when_the_prd_is_written() {
    let talk = Talk::ready_for_prd().await;

    talk.write_from(&[PRD]).await;

    let said = talk.said("prd").await;
    assert_eq!(said.len(), 1);
    assert_eq!(said[0].0, "ai");
    let pieces = ["버전 1", "출력", "검토해", "고칠 점은 대화창", "확정해"];
    assert_in_order(&said[0].1, &pieces);
}

#[tokio::test]
async fn confirms_the_prd_stage_only_once_it_has_a_version() {
    let talk = Talk::ready_for_prd().await;
    assert_refused_to_confirm(&talk).await;

    talk.write_from(&[PRD]).await;

    let response = talk.confirm("prd").await;
    assert_eq!(response.status(), 200);
    let confirmed: Value = response.json().await.unwrap();
    let current = json!({ "kind": "trd", "state": "in_progress" });
    assert_eq!(confirmed["current"], current);
}

/// PRD 단계의 조건이 채워지지 않아 확정되지 않는다.
async fn assert_refused_to_confirm(talk: &Talk) {
    let response = talk.confirm("prd").await;
    assert_eq!(response.status(), 409);
    let refused: Value = response.json().await.unwrap();
    assert_eq!(refused, json!({ "reason": "not_ready" }));
    assert_eq!(talk.saved_stage("prd").await, (None, false, None));
}

#[tokio::test]
async fn a_prd_is_marked_when_an_earlier_stage_changes_only_if_it_has_a_version() {
    let talk = Talk::ready_for_prd().await;
    let rewrite = |body: &str| json!({ "body": body });
    talk.change_agreement("prototype", rewrite("쓰기 전에 고침"))
        .await;
    assert_eq!(talk.saved_stage("prd").await, (None, false, None));
    talk.write_from(&[PRD]).await;

    talk.change_agreement("prototype", rewrite("쓴 뒤에 고침"))
        .await;

    let marked = (None, true, Some("prototype:agreement".to_owned()));
    assert_eq!(talk.saved_stage("prd").await, marked);
}

impl Talk {
    /// PRD 를 쓰기 시작해, AI 가 답하는 도중에 멈춰 둔다.
    async fn start_writing(&self) -> Response {
        self.fake.set_scripts(vec![holding(&[PRD])]);
        let mut response = self.ask_to_make("prd").await;
        assert!(response.chunk().await.unwrap().is_some());
        response
    }

    /// 멈춰 둔 PRD 를 끝까지 쓴 뒤, 이 단계에 표시된 다시 확인의 이유.
    async fn reason_after_writing(&self, writing: Response) -> Option<String> {
        self.fake.release();
        assert_eq!(notices(writing).await.pop().unwrap().0, "done");
        let (_, needs_recheck, reason) = self.saved_stage("prd").await;
        assert_eq!(needs_recheck, reason.is_some());
        reason
    }
}

#[tokio::test]
async fn marks_the_prd_when_the_prototype_got_a_version_while_writing() {
    let talk = Talk::ready_for_prd().await;

    let writing = talk.start_writing().await;
    talk.put_prototype(2, PAGE, "색을 바꿔 주세요").await;

    let reason = talk.reason_after_writing(writing).await;
    assert_eq!(reason.as_deref(), Some("prototype:version"));
}

#[tokio::test]
async fn marks_the_prd_when_an_agreement_changed_while_writing() {
    let talk = Talk::ready_for_prd().await;

    let writing = talk.start_writing().await;
    let rewrite = json!({ "body": "쓰는 사이에 고침" });
    talk.change_agreement("problem", rewrite).await;

    let reason = talk.reason_after_writing(writing).await;
    assert_eq!(reason.as_deref(), Some("problem:agreement"));
}

#[tokio::test]
async fn marks_the_prd_even_if_the_changed_stage_lost_its_confirmation() {
    let talk = Talk::ready_for_prd().await;

    let writing = talk.start_writing().await;
    // 마지막 합의를 버리면 그 단계의 확정도 풀린다.
    let discard = json!({ "state": "discarded" });
    talk.change_agreement("definition", discard).await;
    assert_eq!(talk.saved_stage("definition").await.0, None);

    let reason = talk.reason_after_writing(writing).await;
    assert_eq!(reason.as_deref(), Some("definition:agreement"));
}

#[tokio::test]
async fn leaves_no_mark_when_nothing_changed_while_writing() {
    let talk = Talk::ready_for_prd().await;

    let writing = talk.start_writing().await;
    assert_refused(talk.ask_to_make("prd").await, 409, "busy").await;

    assert_eq!(talk.reason_after_writing(writing).await, None);
    assert_eq!(talk.saved_prds().await.len(), 1);
    assert_refused(talk.ask_to_make("prd").await, 409, "has_versions").await;
    assert_eq!(talk.saved_prds().await.len(), 1);
}

#[tokio::test]
async fn a_failed_call_writes_nothing() {
    use FailureKind::{CliUnavailable, NotConfigured, Other, RateLimited, Truncated};
    let talk = Talk::ready_for_prd().await;
    for kind in [NotConfigured, CliUnavailable, RateLimited, Truncated, Other] {
        // 온전한 PRD 를 보낸 뒤에 실패해도 버전이 아니다.
        talk.fake.set_scripts(vec![failing(&[PRD], kind.into())]);

        let end = notices(talk.ask_to_make("prd").await).await.pop();

        let failed = json!({ "kind": kind, "detail": null });
        assert_eq!(end, Some(("failed".to_owned(), failed)));
    }
    assert!(talk.saved_prds().await.is_empty());
    assert!(talk.said("prd").await.is_empty());
}

#[tokio::test]
async fn leaving_in_the_middle_stops_the_ai_and_writes_nothing() {
    let talk = Talk::ready_for_prd().await;

    drop(talk.start_writing().await);

    wait_until_stopped(&talk.fake).await;
    talk.fake.release();
    assert!(talk.saved_prds().await.is_empty());
    assert_eq!(talk.write_from(&[PRD]).await.0, "done");
}

#[tokio::test]
async fn shows_the_prd_to_its_owner_only() {
    let talk = Talk::ready_for_prd().await;
    talk.write_from(&[PRD]).await;
    let other = Account::new(&talk.base).await;

    for last in ["versions", "versions/1"] {
        let path = talk.path("prd", last);
        let mine = talk.account.send(Http::GET, &path, Value::Null).await;
        assert_eq!(mine.status(), 200);
        let hidden = other.send(Http::GET, &path, Value::Null).await;
        assert_refused(hidden, 404, "not_found").await;
    }
    let path = talk.path("prd", "versions/2");
    let missing = talk.account.send(Http::GET, &path, Value::Null).await;
    assert_refused(missing, 404, "not_found").await;
}

#[tokio::test]
async fn refuses_feedback_on_the_prd_without_keeping_it() {
    let talk = Talk::ready_for_prd().await;
    talk.write_from(&[PRD]).await;
    let said = talk.said("prd").await;
    let path = talk.path("prd", "versions");

    let feedback = json!({ "feedback": "짧게 줄여 주세요" });
    let response = talk.account.send(Http::POST, &path, feedback).await;

    assert_refused(response, 409, "not_ready").await;
    assert_eq!(talk.said("prd").await, said);
    assert_eq!(talk.saved_prds().await.len(), 1);
}

#[tokio::test]
async fn a_prototype_remade_from_feedback_marks_the_written_prd() {
    let talk = Talk::ready_for_prd().await;
    talk.write_from(&[PRD]).await;
    let bigger = PAGE.replace("달력", "큰 달력");

    let end = talk.give_feedback("달력을 키워 주세요", &bigger).await;

    assert_eq!(end.0, "done");
    let marked = (None, true, Some("prototype:version".to_owned()));
    assert_eq!(talk.saved_stage("prd").await, marked);
    assert!(talk.saved_stage("prototype").await.0.is_some());
}
