//! 확정한 결과물을 파일로 내려받는 것.
use std::time::Duration;

use futures_util::future::join;
use qara_server::ai::{FakeAi, Stage};
use qara_server::downloads::{Deliverable, all_deliverables};
use reqwest::{Method as Http, Response, Url};
use serde_json::{Value, json};
use tokio::time::sleep;

use crate::account::Account;
use crate::client::assert_refused;
use crate::conversation::Talk;
use crate::instances::create;
use crate::prd::PRD;
use crate::server::{migrated_pool, start_with_deliverables};
use crate::versions::PAGE;

impl Talk {
    /// 이 결과물을 내려받는다.
    async fn download(&self, deliverable: &str) -> Response {
        let path = format!("/instances/{}/downloads/{deliverable}", self.id);
        self.account.send(Http::GET, &path, Value::Null).await
    }

    /// PRD 의 버전 1 을 쓰고 확정한 데까지 간다.
    async fn with_confirmed_prd() -> Self {
        let talk = Self::ready_for_prd().await;
        assert_eq!(talk.write_from(&[PRD]).await.0, "done");
        assert_eq!(talk.confirm("prd").await.status(), 200);
        talk
    }
}

#[tokio::test]
async fn downloads_the_confirmed_prd_as_it_was_saved() {
    let talk = Talk::with_confirmed_prd().await;

    let response = talk.download("prd").await;

    assert_eq!(response.status(), 200);
    assert_eq!(response.text().await.unwrap(), PRD);
}

/// 브라우저가 저장할 파일의 이름. 화면에 열지 않고 파일로 받으라는 답이어야 한다.
fn file_name(response: &Response) -> String {
    let disposition = header(response, "content-disposition");
    let encoded = disposition.strip_prefix("attachment; filename*=UTF-8''");
    // 주소의 물음 부분으로 읽으면 `%EB` 같은 글자가 풀린다.
    let url = Url::parse(&format!("http://qara/?name={}", encoded.unwrap())).unwrap();
    let (_, name) = url.query_pairs().next().unwrap();
    name.into_owned()
}

/// 답에 있는 헤더의 값.
fn header<'a>(response: &'a Response, name: &str) -> &'a str {
    response.headers()[name].to_str().unwrap()
}

#[tokio::test]
async fn the_prd_is_sent_as_a_file_and_never_shown_in_the_browser() {
    let talk = Talk::with_confirmed_prd().await;

    let response = talk.download("prd").await;

    assert_eq!(file_name(&response), "독서 모임 PRD.md");
    assert_eq!(
        header(&response, "content-type"),
        "text/markdown; charset=utf-8"
    );
    assert_eq!(header(&response, "x-content-type-options"), "nosniff");
    assert_eq!(header(&response, "cache-control"), "no-store");
}

#[tokio::test]
async fn downloads_the_latest_prototype_as_html() {
    let talk = Talk::ready_for_prd().await;
    let second = PAGE.replace("달력", "달력 😀");
    assert_eq!(
        talk.give_feedback("그림을 넣어 주세요", &second).await.0,
        "done"
    );
    assert_eq!(talk.write_from(&[PRD]).await.0, "done");
    assert_eq!(talk.confirm("prd").await.status(), 200);

    let response = talk.download("prototype").await;

    assert_eq!(response.status(), 200);
    assert_eq!(file_name(&response), "독서 모임 프로토타입.html");
    assert_eq!(
        header(&response, "content-type"),
        "text/html; charset=utf-8"
    );
    assert_eq!(header(&response, "x-content-type-options"), "nosniff");
    assert_eq!(response.text().await.unwrap(), second);
}

impl Talk {
    /// 인스턴스의 이름을 이렇게 바꾸고, 내려받은 PRD 의 파일 이름을 돌려준다.
    async fn prd_file_name_in(&self, instance_name: &str) -> String {
        let update = sqlx::query("UPDATE instances SET name = $2 WHERE id = $1");
        let update = update.bind(self.id).bind(instance_name);
        update.execute(&self.pool).await.unwrap();
        file_name(&self.download("prd").await)
    }
}

/// 인스턴스의 이름과, 그때 내려받는 PRD 의 파일 이름.
const FILE_NAMES: [(&str, &str); 7] = [
    ("가계부: 우리집/2026", "가계부 우리집2026 PRD.md"),
    ("???", "qara PRD.md"),
    (r#"a/b\c:d*e?f"g<h>i|j"#, "abcdefghij PRD.md"),
    ("줄\n바꿈\u{7f}\u{85}", "줄바꿈 PRD.md"),
    (" .. 숨은 앱. ", "숨은 앱 PRD.md"),
    (": .앱. /", "앱 PRD.md"),
    ("100% 'a' + b; c=😀", "100% 'a' + b; c=😀 PRD.md"),
];

#[tokio::test]
async fn the_file_name_keeps_only_what_a_file_name_can_hold() {
    let talk = Talk::with_confirmed_prd().await;

    for (instance_name, expected) in FILE_NAMES {
        assert_eq!(talk.prd_file_name_in(instance_name).await, expected);
    }
}

/// 확정한 것이 없어 아무것도 내주지 않는다.
async fn assert_nothing_to_download(talk: &Talk) {
    for deliverable in ["prototype", "prd"] {
        assert_refused(talk.download(deliverable).await, 409, "not_ready").await;
    }
}

#[tokio::test]
async fn gives_nothing_before_the_prd_is_confirmed() {
    let talk = Talk::ready_for_prd().await;
    assert_nothing_to_download(&talk).await;

    assert_eq!(talk.write_from(&[PRD]).await.0, "done");

    assert_nothing_to_download(&talk).await;
}

/// 확정한 PRD 와 프로토타입을 다시 내준다.
async fn assert_both_download(talk: &Talk) {
    for deliverable in ["prototype", "prd"] {
        assert_eq!(talk.download(deliverable).await.status(), 200);
    }
}

#[tokio::test]
async fn gives_nothing_once_a_new_version_takes_back_the_confirmation() {
    let talk = Talk::with_confirmed_prd().await;
    assert_both_download(&talk).await;

    assert!(talk.renew_prd().await.unconfirmed);

    assert_nothing_to_download(&talk).await;
}

#[tokio::test]
async fn gives_nothing_while_the_prd_must_be_checked_again() {
    let talk = Talk::with_confirmed_prd().await;
    let rewrite = json!({ "body": "고친 것" });
    talk.change_agreement("prototype", rewrite).await;
    assert!(talk.saved_stage("prd").await.1);

    assert_nothing_to_download(&talk).await;

    assert_eq!(talk.confirm("prd").await.status(), 200);
    assert_both_download(&talk).await;
}

#[tokio::test]
async fn hides_the_downloads_from_others_and_unknown_names() {
    let talk = Talk::with_confirmed_prd().await;
    let path = format!("/instances/{}/downloads/prd", talk.id);
    let ask = async |who: &Account, path: &str| who.send(Http::GET, path, Value::Null).await;

    let other = Account::new(&talk.base).await;
    assert_refused(ask(&other, &path).await, 404, "not_found").await;
    for path in ["/instances/0/downloads/prd", "/instances/x/downloads/prd"] {
        assert_refused(ask(&talk.account, path).await, 404, "not_found").await;
    }
    let stranger = Account::logged_out(&talk.base);
    assert_refused(ask(&stranger, &path).await, 401, "not_logged_in").await;
    for name in ["trd", "PRD", "problem", "%FF"] {
        assert_refused(talk.download(name).await, 404, "not_found").await;
    }
}

#[tokio::test]
async fn waits_for_a_new_version_that_is_not_saved_yet() {
    let talk = Talk::with_confirmed_prd().await;
    let mut saving = talk.pool.begin().await.unwrap();
    let take_back = "UPDATE stages SET confirmed_at = NULL WHERE instance_id = $1 AND kind = 'prd'";
    let take_back = sqlx::query(take_back).bind(talk.id);
    take_back.execute(&mut *saving).await.unwrap();

    let save_later = async {
        sleep(Duration::from_millis(300)).await;
        saving.commit().await.unwrap();
    };
    let (response, ()) = join(talk.download("prd"), save_later).await;

    assert_refused(response, 409, "not_ready").await;
}

/// 뒤의 단계가 더할 결과물을 대신한다. 문제인식만 확정하면 내준다.
const NOTE: Deliverable = Deliverable {
    name: "note",
    confirmed: Stage::Problem,
    suffix: "쪽지",
    extension: "txt",
    content_type: "text/plain; charset=utf-8",
    content: |_, instance_id| Box::pin(async move { Ok(format!("{instance_id} 의 쪽지")) }),
};

impl Talk {
    /// 쪽지도 내려받을 수 있는 서버에 새 계정과 이 이름의 인스턴스를 만든다.
    async fn with_note_in(instance_name: &str) -> Self {
        let with_note = all_deliverables().into_iter().chain([NOTE]).collect();
        let (pool, fake) = (migrated_pool().await, FakeAi::default());
        let base = start_with_deliverables(pool.clone(), with_note).await;
        let account = Account::new(&base).await;
        let created = create(&account, instance_name).await;
        let id = created["id"].as_i64().unwrap();
        Self {
            pool,
            fake,
            base,
            account,
            id,
        }
    }
}

#[tokio::test]
async fn another_registered_deliverable_follows_the_same_rules() {
    let talk = Talk::with_note_in("가계부: 우리집/2026").await;
    assert_refused(talk.download("note").await, 409, "not_ready").await;
    talk.put_confirmed("problem").await;

    let response = talk.download("note").await;

    assert_eq!(file_name(&response), "가계부 우리집2026 쪽지.txt");
    assert_eq!(
        header(&response, "content-type"),
        "text/plain; charset=utf-8"
    );
    let note = format!("{} 의 쪽지", talk.id);
    assert_eq!(response.text().await.unwrap(), note);
    assert_refused(talk.download("prd").await, 409, "not_ready").await;
}
