use qara_server::ai::{FailureKind, Stage};
use reqwest::{Method as Http, Response};
use serde_json::{Value, json};

use crate::account::Account;
use crate::ai_ask::{failing, holding, saying};
use crate::ai_connections::API_KEY;
use crate::client::assert_refused;
use crate::conversation::{Talk, assert_in_order, notices, wait_until_stopped};

/// 온전한 프로토타입 하나.
pub const PAGE: &str = "<!DOCTYPE html>\n<html><body>달력</body></html>";

/// 저장된 버전 한 줄. 번호, 내용, 피드백.
pub type SavedVersion = (i32, String, Option<String>);

impl Talk {
    /// 이 단계의 결과물을 만들어 달라고 한다.
    pub async fn ask_to_make(&self, kind: &str) -> Response {
        let path = self.path(kind, "versions");
        self.account.send(Http::POST, &path, Value::Null).await
    }

    /// AI 가 이렇게 답할 때 프로토타입을 만들고, 마지막 알림을 돌려준다.
    pub async fn make_from(&self, answer: &[&str]) -> (String, Value) {
        self.fake.set_scripts(vec![saying(answer)]);
        let all = notices(self.ask_to_make("prototype").await).await;
        all.last().unwrap().clone()
    }

    /// DB 에 저장된 프로토타입의 버전들.
    pub async fn saved_versions(&self) -> Vec<SavedVersion> {
        let select = "SELECT number, versions.body, feedback
                      FROM versions JOIN stages ON stages.id = stage_id
                      WHERE instance_id = $1 AND kind = 'prototype' ORDER BY number";
        let select = sqlx::query_as(select).bind(self.id);
        select.fetch_all(&self.pool).await.unwrap()
    }
}

#[tokio::test]
async fn makes_the_first_version_before_the_definition_is_confirmed() {
    let talk = Talk::new().await;
    talk.agree_in("definition").await;

    let end = talk
        .make_from(&["<!DOCTYPE html>\n<html>", "<body>달력</body></html>"])
        .await;

    assert_eq!(end, ("done".to_owned(), json!({ "number": 1 })));
    assert_eq!(talk.saved_versions().await, [(1, PAGE.to_owned(), None)]);
}

impl Talk {
    /// 이 계정의 Claude 에 API 키를 저장한다.
    pub async fn save_api_key(&self) {
        let connection = json!({ "method": "api", "api_key": API_KEY });
        assert_eq!(self.account.save_claude(connection).await.status(), 204);
    }
}

/// 단계마다 남기는 합의와 버리는 합의.
const SETTLED: [[&str; 3]; 3] = [
    ["problem", "날짜를 못 정한다", "버린 불편"],
    ["definition", "모임장을 돕는다", "버린 대상"],
    ["prototype", "달력 화면이 있다", "버린 화면"],
];

#[tokio::test]
async fn sends_the_ai_every_standing_agreement_and_nothing_private() {
    let talk = Talk::new().await;
    for [kind, kept, dropped] in SETTLED {
        talk.agree_and_discard(kind, kept, dropped).await;
    }
    talk.save_api_key().await;

    talk.make_from(&[PAGE]).await;

    let call = talk.fake.calls().pop().unwrap();
    assert_eq!(call.stage, Some(Stage::Prototype));
    let kept = SETTLED.map(|[_, kept, _]| kept);
    assert_in_order(&call.prompt, &["독서 모임"]);
    assert_in_order(&call.prompt, &kept);
    assert_nothing_private(&call.prompt, &talk.account.email);
}

/// 버린 합의, 합의가 되지 않은 말, 계정의 이메일과 API 키가 글에 없다.
pub fn assert_nothing_private(prompt: &str, email: &str) {
    for held_back in ["버린", API_KEY, email, "불편한 점", "<person>"] {
        assert!(!prompt.contains(held_back), "{held_back}");
    }
}

#[tokio::test]
async fn refuses_to_make_without_an_agreement_in_the_definition() {
    let talk = Talk::new().await;
    talk.agree_in("problem").await;
    talk.agree_in("prototype").await;
    talk.agree_in("definition").await;
    let discard = json!({ "state": "discarded" });
    talk.change_agreement("definition", discard).await;
    let calls = talk.fake.calls().len();

    let response = talk.ask_to_make("prototype").await;

    assert_refused(response, 409, "not_ready").await;
    assert!(talk.saved_versions().await.is_empty());
    assert_eq!(talk.fake.calls().len(), calls);
}

#[tokio::test]
async fn refuses_to_make_the_first_version_twice() {
    let talk = Talk::new().await;
    talk.agree_in("definition").await;
    talk.make_from(&[PAGE]).await;
    let calls = talk.fake.calls().len();

    let response = talk
        .ask_to_revise("prototype", json!({ "first": true }))
        .await;

    assert_refused(response, 409, "has_versions").await;
    assert_eq!(talk.saved_versions().await.len(), 1);
    assert_eq!(talk.fake.calls().len(), calls);
}

#[tokio::test]
async fn makes_only_one_version_at_a_time() {
    let talk = Talk::new().await;
    talk.agree_in("definition").await;
    talk.fake.set_scripts(vec![holding(&[PAGE])]);
    let mut first = talk.ask_to_make("prototype").await;
    assert!(first.chunk().await.unwrap().is_some());

    let second = talk.ask_to_make("prototype").await;

    assert_refused(second, 409, "busy").await;
    talk.fake.release();
    let end = notices(first).await.pop().unwrap();
    assert_eq!(end, ("done".to_owned(), json!({ "number": 1 })));
    assert_eq!(talk.saved_versions().await.len(), 1);
}

#[tokio::test]
async fn keeps_only_the_document_when_the_answer_says_more() {
    let talk = Talk::new().await;
    talk.agree_in("definition").await;
    let page = "<html lang=\"ko\"><body>`</html>` 도 글이다</body></html>";

    let answer = ["만들었습니다.\n```html\n", page, "\n```\n눌러 보세요."];
    let end = talk.make_from(&answer).await;

    assert_eq!(end.0, "done");
    assert_eq!(talk.saved_versions().await, [(1, page.to_owned(), None)]);
}

#[tokio::test]
async fn makes_no_version_from_an_answer_that_is_not_a_whole_document() {
    let talk = Talk::new().await;
    talk.agree_in("definition").await;
    let said = talk.said("prototype").await;

    let broken = [
        "<!DOCTYPE html><html><body>잘린",
        "달력입니다</html>",
        "",
        "</html><html>",
    ];
    for answer in broken {
        let end = talk.make_from(&[answer]).await;
        let failed = json!({ "kind": "bad_format", "detail": null });
        assert_eq!(end, ("failed".to_owned(), failed), "{answer}");
    }

    assert!(talk.saved_versions().await.is_empty());
    assert_eq!(talk.said("prototype").await, said);
}

#[tokio::test]
async fn the_ai_says_one_line_when_the_version_is_made() {
    let talk = Talk::new().await;
    talk.agree_in("definition").await;

    talk.make_from(&[PAGE]).await;

    let read = talk.read("prototype").await;
    let messages = read["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0]["speaker"], "ai");
    assert_eq!(messages[0]["proposals"], json!([]));
    let body = messages[0]["body"].as_str().unwrap();
    assert_in_order(body, &["버전 1", "열어 보고", "고칠 점"]);
}

impl Talk {
    /// 이 단계의 버전에 딸린 주소를 읽는다.
    pub async fn read_versions(&self, kind: &str, last: &str) -> Response {
        let path = self.path(kind, last);
        self.account.send(Http::GET, &path, Value::Null).await
    }
}

#[tokio::test]
async fn lists_the_versions_without_their_bodies() {
    let talk = Talk::new().await;
    talk.agree_in("definition").await;
    let none = talk.read_versions("prototype", "versions").await;
    assert_eq!(none.json::<Value>().await.unwrap(), json!([]));

    talk.make_from(&[PAGE]).await;

    let read = talk.read_versions("prototype", "versions").await;
    let read: Value = read.json().await.unwrap();
    let created_at = &read[0]["created_at"];
    assert!(created_at.is_string());
    let first = json!({ "number": 1, "feedback": null, "created_at": created_at });
    assert_eq!(read, json!([first]));
}

#[tokio::test]
async fn reads_one_version_with_its_body() {
    let talk = Talk::new().await;
    talk.agree_in("definition").await;
    talk.make_from(&[PAGE]).await;

    let read = talk.read_versions("prototype", "versions/1").await;

    assert_eq!(read.status(), 200);
    let read: Value = read.json().await.unwrap();
    let created_at = &read["created_at"];
    assert!(created_at.is_string());
    let whole = json!({ "number": 1, "body": PAGE, "feedback": null, "created_at": created_at });
    assert_eq!(read, whole);
}

#[tokio::test]
async fn a_version_that_does_not_exist_is_not_found() {
    let talk = Talk::new().await;
    talk.agree_in("definition").await;
    talk.make_from(&[PAGE]).await;

    for number in ["2", "0", "-1", "99999999999", "first"] {
        let last = format!("versions/{number}");
        let response = talk.read_versions("prototype", &last).await;
        assert_refused(response, 404, "not_found").await;
    }
}

/// 버전에 딸린 주소를 부르는 방법 셋. 방법과 주소의 끝.
fn every_request() -> [(Http, &'static str); 3] {
    [
        (Http::GET, "versions"),
        (Http::POST, "versions"),
        (Http::GET, "versions/1"),
    ]
}

#[tokio::test]
async fn only_the_prototype_and_the_prd_have_versions() {
    let talk = Talk::new().await;

    for kind in ["problem", "definition", "trd", "design", "unknown"] {
        for (http, last) in every_request() {
            let path = talk.path(kind, last);
            let response = talk.account.send(http, &path, Value::Null).await;
            assert_refused(response, 404, "not_found").await;
        }
    }

    let prd = talk.read_versions("prd", "versions").await;
    assert_eq!(prd.json::<Value>().await.unwrap(), json!([]));
}

#[tokio::test]
async fn hides_the_versions_of_other_accounts() {
    let talk = Talk::new().await;
    talk.agree_in("definition").await;
    talk.make_from(&[PAGE]).await;
    let calls = talk.fake.calls().len();
    let other = Account::new(&talk.base).await;
    let visitor = Account::logged_out(&talk.base);

    for (http, last) in every_request() {
        let path = talk.path("prototype", last);
        let response = other.send(http.clone(), &path, Value::Null).await;
        assert_refused(response, 404, "not_found").await;
        let response = visitor.send(http, &path, Value::Null).await;
        assert_refused(response, 401, "not_logged_in").await;
    }

    assert_eq!(talk.fake.calls().len(), calls);
}

#[tokio::test]
async fn a_failed_call_makes_nothing_and_can_be_tried_again() {
    use FailureKind::{CliUnavailable, NotConfigured, Other, RateLimited, Truncated};
    let talk = Talk::new().await;
    talk.agree_in("definition").await;
    for kind in [NotConfigured, CliUnavailable, RateLimited, Truncated, Other] {
        // 온전한 문서를 보낸 뒤에 실패해도 버전이 아니다.
        talk.fake.set_scripts(vec![failing(&[PAGE], kind.into())]);

        let end = notices(talk.ask_to_make("prototype").await).await.pop();

        let failed = json!({ "kind": kind, "detail": null });
        assert_eq!(end, Some(("failed".to_owned(), failed)));
    }
    assert!(talk.saved_versions().await.is_empty());
    assert!(talk.said("prototype").await.is_empty());

    assert_eq!(talk.make_from(&[PAGE]).await.0, "done");
}

#[tokio::test]
async fn leaving_in_the_middle_stops_the_ai_and_frees_the_stage() {
    let talk = Talk::new().await;
    talk.agree_in("definition").await;
    talk.fake.set_scripts(vec![holding(&[PAGE])]);
    let mut response = talk.ask_to_make("prototype").await;
    assert!(response.chunk().await.unwrap().is_some());

    drop(response);

    wait_until_stopped(&talk.fake).await;
    talk.fake.release();
    assert!(talk.saved_versions().await.is_empty());
    assert!(talk.said("prototype").await.is_empty());
    assert_eq!(talk.make_from(&[PAGE]).await.0, "done");
}

#[tokio::test]
async fn confirms_the_prototype_stage_once_it_has_a_version() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.settle("definition").await;
    talk.make_from(&[PAGE]).await;

    // 합의는 없어도 된다.
    let response = talk.confirm("prototype").await;

    assert_eq!(response.status(), 200);
    let confirmed: Value = response.json().await.unwrap();
    let current = json!({ "kind": "prd", "state": "in_progress" });
    assert_eq!(confirmed["current"], current);
}

#[tokio::test]
async fn a_prototype_with_only_a_version_is_marked_when_the_definition_changes() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.settle("definition").await;
    talk.make_from(&[PAGE]).await;

    let rewrite = json!({ "body": "고친 문장" });
    talk.change_agreement("definition", rewrite).await;

    let marked = (None, true, Some("definition:agreement".to_owned()));
    assert_eq!(talk.saved_stage("prototype").await, marked);
}

#[tokio::test]
async fn changing_an_agreement_of_a_confirmed_prototype_keeps_it_confirmed() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.settle("definition").await;
    talk.agree_in("prototype").await;
    talk.make_from(&[PAGE]).await;
    assert_eq!(talk.confirm("prototype").await.status(), 200);
    talk.put_confirmed("prd").await;
    let before = talk.saved_stage("prototype").await;

    // 마지막 합의를 버려도 확정할 조건은 버전이라 확정이 풀리지 않는다.
    let discard = json!({ "state": "discarded" });
    talk.change_agreement("prototype", discard).await;

    assert_eq!(talk.saved_stage("prototype").await, before);
    let (confirmed_at, needs_recheck, reason) = talk.saved_stage("prd").await;
    assert!(confirmed_at.is_some() && needs_recheck);
    assert_eq!(reason.as_deref(), Some("prototype:agreement"));
}

#[tokio::test]
async fn the_document_starts_at_its_doctype_even_if_the_answer_names_the_tag_first() {
    let talk = Talk::new().await;
    talk.agree_in("definition").await;

    let end = talk
        .make_from(&["요청하신 `<html>` 문서입니다.\n", PAGE])
        .await;

    assert_eq!(end.0, "done");
    assert_eq!(talk.saved_versions().await, [(1, PAGE.to_owned(), None)]);
}

impl Talk {
    /// 프로토타입을 만드는 도중에 이 단계의 합의를 고치고, 끝까지 만든다.
    async fn make_while_rewriting(&self, kind: &str) {
        self.fake.set_scripts(vec![holding(&[PAGE])]);
        let mut response = self.ask_to_make("prototype").await;
        assert!(response.chunk().await.unwrap().is_some());
        let rewrite = json!({ "body": "만드는 사이에 고친 문장" });
        self.change_agreement(kind, rewrite).await;
        self.fake.release();
        assert_eq!(notices(response).await.pop().unwrap().0, "done");
    }
}

#[tokio::test]
async fn marks_the_stage_when_a_confirmed_earlier_one_changed_while_making() {
    let talk = Talk::new().await;
    talk.settle("problem").await;
    talk.settle("definition").await;

    talk.make_while_rewriting("definition").await;

    assert_eq!(talk.saved_versions().await.len(), 1);
    let marked = (None, true, Some("definition:agreement".to_owned()));
    assert_eq!(talk.saved_stage("prototype").await, marked);
}

impl Talk {
    /// 프로토타입 단계에 합의만 남긴 채 확정한 문제정의를 고쳐, 다시 확인이 표시된 데까지 간다.
    async fn mark_prototype(&self) {
        self.settle("problem").await;
        self.settle("definition").await;
        self.agree_in("prototype").await;
        let rewrite = json!({ "body": "만들기 전에 고친 문장" });
        self.change_agreement("definition", rewrite).await;
        assert!(self.saved_stage("prototype").await.1);
    }
}

#[tokio::test]
async fn the_first_version_made_from_what_is_settled_now_clears_the_mark() {
    let talk = Talk::new().await;
    talk.mark_prototype().await;

    talk.make_from(&[PAGE]).await;

    assert_eq!(talk.saved_stage("prototype").await, (None, false, None));
}

#[tokio::test]
async fn a_change_in_an_unconfirmed_earlier_stage_while_making_marks_nothing() {
    let talk = Talk::new().await;
    talk.agree_in("definition").await;

    talk.make_while_rewriting("definition").await;

    assert_eq!(talk.saved_stage("prototype").await, (None, false, None));
}

#[tokio::test]
async fn a_failed_making_keeps_the_mark() {
    let talk = Talk::new().await;
    talk.mark_prototype().await;
    let before = talk.saved_stage("prototype").await;

    assert_eq!(talk.make_from(&["<html>끊긴 화면"]).await.0, "failed");

    assert_eq!(talk.saved_stage("prototype").await, before);
}
