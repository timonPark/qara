use futures_util::future::join;
use qara_server::ai::Stage;
use reqwest::{Method as Http, Response};
use serde_json::{Value, json};

use crate::account::Account;
use crate::ai_ask::saying;
use crate::client::assert_refused;
use crate::conversation::{Talk, assert_in_order, notices};
use crate::instances::{KINDS, create};

impl Talk {
    /// 이 단계에서 말을 보내고, 가짜 AI 가 이렇게 답하게 한다. 대화에 남은 그 답을 돌려준다.
    pub async fn hear(&self, kind: &str, answer: &str) -> Value {
        self.fake.set_scripts(vec![saying(&[answer])]);
        let last = notices(self.send(kind, "말").await).await.pop();
        let (event, message) = last.unwrap();
        assert_eq!(event, "done");
        message
    }

    /// 이 단계의 마지막 말.
    async fn last(&self, kind: &str) -> Value {
        let read = self.read(kind).await;
        read["messages"].as_array().unwrap().last().unwrap().clone()
    }
}

/// 아직 누르지 않은 제안.
fn proposed(no: i64, text: &str) -> Value {
    json!({ "no": no, "text": text, "state": "proposed" })
}

#[tokio::test]
async fn tells_the_proposals_apart_from_the_rest_of_the_answer() {
    let talk = Talk::new().await;

    let answer = "그렇군요.\n누가 정하나요?\n\n[제안] 날짜를 못 정한다\n[제안]주말에 만난다 ";
    let heard = talk.hear("problem", answer).await;

    assert_eq!(heard["body"], "그렇군요.\n누가 정하나요?");
    let proposals = [
        proposed(1, "날짜를 못 정한다"),
        proposed(2, "주말에 만난다"),
    ];
    assert_eq!(heard["proposals"], json!(proposals));
    assert_eq!(talk.last("problem").await, heard);
    assert_eq!(talk.said("problem").await.last().unwrap().1, answer);
}

#[tokio::test]
async fn a_line_that_is_not_a_proposal_stays_in_the_answer_without_the_mark() {
    let talk = Talk::new().await;
    let (longest, too_long) = ("가".repeat(500), "나".repeat(501));

    let answer = format!(
        "먼저 [제안] 을 봅시다.\n[제안] {too_long}\n[제안]\n- [제안] 목록 기호\n[제안] {longest}"
    );
    let heard = talk.hear("problem", &answer).await;

    let body = format!("먼저 을 봅시다.\n{too_long}\n\n- 목록 기호");
    assert_eq!(heard["body"], body);
    assert_eq!(heard["proposals"], json!([proposed(1, &longest)]));
}

impl Talk {
    /// 이 단계의 합의에 딸린 주소에 보낸다.
    pub async fn agree(&self, kind: &str, message: &Value, no: i64) -> Response {
        let picked = json!({ "message_id": message["id"], "proposal_no": no });
        let path = self.path(kind, "agreements");
        self.account.send(Http::POST, &path, picked).await
    }

    /// 이 인스턴스에 저장된 합의들. 문장, 상태, 나온 말, 제안의 번호.
    async fn saved(&self) -> Vec<(String, String, i64, i16)> {
        let select = "SELECT agreements.body, state, message_id, proposal_no
                      FROM agreements JOIN stages ON stages.id = stage_id
                      WHERE instance_id = $1 ORDER BY agreements.id";
        let select = sqlx::query_as(select).bind(self.id);
        select.fetch_all(&self.pool).await.unwrap()
    }
}

/// 합의를 바꾼 답에 실린 합의.
async fn agreement(response: Response) -> Value {
    assert_eq!(response.status(), 200);
    let answer: Value = response.json().await.unwrap();
    assert_eq!(answer.as_object().unwrap().len(), 3);
    answer["agreement"].clone()
}

#[tokio::test]
async fn records_only_the_proposal_i_picked() {
    let talk = Talk::new().await;
    let heard = talk.hear("problem", "네\n[제안] 하나\n[제안] 둘").await;
    assert!(talk.saved().await.is_empty());

    let agreed = agreement(talk.agree("problem", &heard, 2).await).await;

    let id = heard["id"].as_i64().unwrap();
    let expected = ("둘".to_owned(), "agreed".to_owned(), id, 2);
    assert_eq!(talk.saved().await, [expected]);
    let shown = ["body", "state", "message_id", "proposal_no"].map(|name| &agreed[name]);
    assert_eq!(
        shown,
        [&json!("둘"), &json!("agreed"), &json!(id), &json!(2)]
    );
    assert!(agreed["id"].is_i64() && agreed["created_at"].is_string());
    assert_eq!(agreed["created_at"], agreed["updated_at"]);
    assert_eq!(agreed.as_object().unwrap().len(), 7);
}

/// 이 말의 제안들의 상태.
fn states(message: &Value) -> Vec<&str> {
    let proposals = message["proposals"].as_array().unwrap().iter();

    proposals
        .map(|proposal| proposal["state"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn the_talk_tells_which_proposals_were_agreed() {
    let talk = Talk::new().await;
    let heard = talk.hear("problem", "[제안] 하나\n[제안] 둘").await;

    agreement(talk.agree("problem", &heard, 1).await).await;

    assert_eq!(states(&talk.last("problem").await), ["agreed", "proposed"]);
}

impl Talk {
    /// 이 단계의 합의들. 버린 것도 들어 있다.
    pub async fn agreements(&self, kind: &str) -> Vec<Value> {
        let path = self.path(kind, "agreements");
        let response = self.account.send(Http::GET, &path, Value::Null).await;
        assert_eq!(response.status(), 200);
        response.json().await.unwrap()
    }
}

#[tokio::test]
async fn lists_the_agreements_of_the_stage_in_the_order_i_recorded_them() {
    let talk = Talk::new().await;
    let heard = talk.hear("problem", "[제안] 하나\n[제안] 둘").await;
    let elsewhere = talk.hear("definition", "[제안] 다른 단계").await;

    let second = agreement(talk.agree("problem", &heard, 2).await).await;
    let first = agreement(talk.agree("problem", &heard, 1).await).await;
    agreement(talk.agree("definition", &elsewhere, 1).await).await;

    assert_eq!(talk.agreements("problem").await, [second, first]);
}

#[tokio::test]
async fn one_proposal_becomes_one_agreement_however_often_i_pick_it() {
    let talk = Talk::new().await;
    let heard = talk.hear("problem", "[제안] 하나").await;
    let pick = || talk.agree("problem", &heard, 1);

    let (first, second) = join(pick(), pick()).await;

    let (first, second) = (agreement(first).await, agreement(second).await);
    assert_eq!(first, second);
    assert_eq!(agreement(pick().await).await, first);
    assert_eq!(talk.agreements("problem").await, [first]);
}

impl Talk {
    /// 이 번호의 합의를 이렇게 바꿔 달라고 한다.
    async fn change(&self, id: &Value, change: Value) -> Response {
        let path = format!("/instances/{}/agreements/{id}", self.id);
        self.account.send(Http::PATCH, &path, change).await
    }

    /// 문제인식 단계에서 제안들이 든 답을 듣고 모두 합의한다. 그 답과 합의들을 돌려준다.
    async fn agree_all(&self, sentences: &[&str]) -> (Value, Vec<Value>) {
        let answer: Vec<String> = sentences
            .iter()
            .map(|text| format!("[제안] {text}"))
            .collect();
        let heard = self.hear("problem", &answer.join("\n")).await;
        for no in (1..).take(sentences.len()) {
            agreement(self.agree("problem", &heard, no).await).await;
        }
        (heard, self.agreements("problem").await)
    }
}

/// 이 합의에서 상태와 마지막으로 바뀐 시각만 달라진 것.
fn with_state(before: &Value, state: &str, updated_at: &Value) -> Value {
    let mut after = before.clone();
    after["state"] = json!(state);
    after["updated_at"] = updated_at.clone();
    after
}

#[tokio::test]
async fn a_discarded_agreement_stays_and_comes_back_to_its_place() {
    let talk = Talk::new().await;
    let (_, before) = talk.agree_all(&["하나", "둘"]).await;
    let id = &before[0]["id"];

    let gone = agreement(talk.change(id, json!({ "state": "discarded" })).await).await;

    assert_eq!(
        gone,
        with_state(&before[0], "discarded", &gone["updated_at"])
    );
    assert_ne!(gone["updated_at"], before[0]["updated_at"]);
    assert_eq!(
        talk.agreements("problem").await,
        [gone.clone(), before[1].clone()]
    );
    assert_eq!(states(&talk.last("problem").await), ["discarded", "agreed"]);

    let back = agreement(talk.change(id, json!({ "state": "agreed" })).await).await;

    assert_eq!(back, with_state(&before[0], "agreed", &back["updated_at"]));
    assert_ne!(back["updated_at"], gone["updated_at"]);
    assert_eq!(talk.agreements("problem").await, [back, before[1].clone()]);
}

#[tokio::test]
async fn picking_the_proposal_of_a_discarded_agreement_brings_it_back() {
    let talk = Talk::new().await;
    let (heard, before) = talk.agree_all(&["하나"]).await;
    let id = &before[0]["id"];
    let gone = agreement(talk.change(id, json!({ "state": "discarded" })).await).await;

    let back = agreement(talk.agree("problem", &heard, 1).await).await;

    assert_eq!(back, with_state(&before[0], "agreed", &back["updated_at"]));
    assert_ne!(back["updated_at"], gone["updated_at"]);
    assert_eq!(talk.agreements("problem").await, [back]);
}

#[tokio::test]
async fn rewriting_changes_only_the_sentence_and_joins_its_lines() {
    let talk = Talk::new().await;
    let (_, before) = talk.agree_all(&["하나"]).await;
    let (start, end) = ("가".repeat(249), "나".repeat(250));

    let typed = json!({ "body": format!("\n {start} \r\n\n{end}\n") });
    let after = agreement(talk.change(&before[0]["id"], typed).await).await;

    let mut expected = with_state(&before[0], "agreed", &after["updated_at"]);
    expected["body"] = json!(format!("{start} {end}"));
    assert_eq!(after, expected);
    assert_ne!(after["updated_at"], before[0]["updated_at"]);
    assert_eq!(talk.agreements("problem").await, [after]);
}

#[tokio::test]
async fn a_rewritten_agreement_keeps_its_proposal_agreed() {
    let talk = Talk::new().await;
    let (heard, before) = talk.agree_all(&["하나"]).await;
    let rewrite = json!({ "body": "고친 것" });
    let after = agreement(talk.change(&before[0]["id"], rewrite).await).await;

    let shown = &talk.last("problem").await["proposals"][0];
    assert_eq!(
        shown,
        &json!({ "no": 1, "text": "하나", "state": "agreed" })
    );
    assert_eq!(
        agreement(talk.agree("problem", &heard, 1).await).await,
        after
    );
    assert_eq!(talk.agreements("problem").await, [after]);
}

#[tokio::test]
async fn refuses_a_missing_or_long_sentence() {
    let talk = Talk::new().await;
    let (_, before) = talk.agree_all(&["하나"]).await;

    let too_long = "가".repeat(501);
    for (body, reason) in [
        ("", "agreement_missing"),
        (" \n\t ", "agreement_missing"),
        (&too_long, "agreement_too_long"),
    ] {
        let response = talk.change(&before[0]["id"], json!({ "body": body })).await;
        assert_refused(response, 422, reason).await;
    }

    assert_eq!(talk.agreements("problem").await, before);
}

#[tokio::test]
async fn a_discarded_agreement_cannot_be_rewritten() {
    let talk = Talk::new().await;
    let (_, before) = talk.agree_all(&["하나"]).await;
    let id = &before[0]["id"];
    let gone = agreement(talk.change(id, json!({ "state": "discarded" })).await).await;

    let response = talk.change(id, json!({ "body": "고친 문장" })).await;

    assert_refused(response, 409, "agreement_discarded").await;
    assert_eq!(talk.agreements("problem").await, [gone]);
}

#[tokio::test]
async fn saving_what_is_already_so_changes_nothing() {
    let talk = Talk::new().await;
    let (_, before) = talk.agree_all(&["하나"]).await;

    for same in [json!({ "body": " 하나\n" }), json!({ "state": "agreed" })] {
        let after = agreement(talk.change(&before[0]["id"], same).await).await;
        assert_eq!(after, before[0]);
    }

    assert_eq!(talk.agreements("problem").await, before);
}

impl Talk {
    /// 이 단계에 AI 의 말을 바로 남긴다. 아직 대화를 열지 않은 단계에 쓴다.
    async fn leave_answer(&self, kind: &str, body: &str) -> Value {
        let insert = "INSERT INTO messages (stage_id, speaker, body)
                      SELECT id, 'ai', $3 FROM stages WHERE instance_id = $1 AND kind = $2";
        let insert = sqlx::query(insert).bind(self.id).bind(kind).bind(body);
        insert.execute(&self.pool).await.unwrap();
        self.last(kind).await
    }
}

#[tokio::test]
async fn the_prototype_stage_takes_agreements_and_the_later_ones_do_not() {
    let talk = Talk::new().await;
    let heard = talk.leave_answer("prototype", "[제안] 큰 글씨").await;
    let agreed = agreement(talk.agree("prototype", &heard, 1).await).await;
    assert_eq!(talk.agreements("prototype").await, [agreed]);

    for kind in &KINDS[3..] {
        let heard = talk.leave_answer(kind, "[제안] 큰 글씨").await;
        let read = talk.path(kind, "agreements");
        let read = talk.account.send(Http::GET, &read, Value::Null).await;
        for response in [talk.agree(kind, &heard, 1).await, read] {
            assert_refused(response, 400, "stage_without_agreements").await;
        }
    }

    assert_eq!(talk.saved().await.len(), 1);
}

#[tokio::test]
async fn tells_the_ai_how_to_propose_and_what_was_agreed_and_discarded_here() {
    let talk = Talk::new().await;
    let (_, before) = talk.agree_all(&["남길 것", "버릴 것", "고칠 것"]).await;
    let change = |index: usize, change| talk.change(&before[index]["id"], change);
    agreement(change(1, json!({ "state": "discarded" })).await).await;
    agreement(change(2, json!({ "body": "고친 것" })).await).await;

    talk.hear("problem", "네").await;

    let prompt = &talk.fake.calls().pop().unwrap().prompt;
    let sent = [
        "[제안] ",
        "# 이 단계에서 합의한 것\n\n- 남길 것\n- 고친 것\n\n",
        "버린 합의",
        "다시 제안하지 않습니다",
        "\n\n- 버릴 것\n\n",
        "# 지금까지의 대화",
        "[제안] 남길 것\n[제안] 버릴 것\n[제안] 고칠 것\n</ai>",
    ];
    assert_in_order(prompt, &sent);
}

#[tokio::test]
async fn tells_the_ai_what_was_agreed_in_the_earlier_stages_but_not_what_was_discarded() {
    let talk = Talk::new().await;
    let (_, before) = talk.agree_all(&["인식에서 정함", "인식에서 버림"]).await;
    let discard = json!({ "state": "discarded" });
    agreement(talk.change(&before[1]["id"], discard).await).await;
    let heard = talk.hear("definition", "[제안] 정의에서 정함").await;
    agreement(talk.agree("definition", &heard, 1).await).await;

    talk.hear("definition", "네").await;
    talk.hear("problem", "네").await;

    let calls = talk.fake.calls();
    let [definition, problem] = [2, 1].map(|back| &calls[calls.len() - back]);
    let sent = [
        "# 앞의 문제인식 단계에서 합의한 것\n\n- 인식에서 정함\n\n",
        "# 이 단계에서 합의한 것\n\n- 정의에서 정함\n\n",
    ];
    assert_in_order(&definition.prompt, &sent);
    assert!(!definition.prompt.contains("인식에서 버림"));
    assert!(!problem.prompt.contains("정의에서 정함"));
}

impl Talk {
    /// 이 단계에서 제안 둘을 듣고, 첫째는 합의하고 둘째는 합의했다가 버린다.
    pub async fn agree_and_discard(&self, kind: &str, kept: &str, dropped: &str) {
        let answer = format!("[제안] {kept}\n[제안] {dropped}");
        let heard = self.hear(kind, &answer).await;
        agreement(self.agree(kind, &heard, 1).await).await;
        let extra = agreement(self.agree(kind, &heard, 2).await).await;
        let discard = json!({ "state": "discarded" });
        agreement(self.change(&extra["id"], discard).await).await;
    }
}

#[tokio::test]
async fn the_prototype_stage_tells_the_ai_everything_settled_so_far() {
    let talk = Talk::new().await;
    talk.agree_and_discard("problem", "날짜가 문제", "장소가 문제")
        .await;
    talk.agree_and_discard("definition", "모임장을 돕는다", "회원을 돕는다")
        .await;
    talk.agree_and_discard("prototype", "달력 화면", "채팅 화면")
        .await;

    talk.hear("prototype", "네").await;

    let call = talk.fake.calls().pop().unwrap();
    assert_eq!(call.stage, Some(Stage::Prototype));
    assert_in_order(&call.prompt, &SENT_IN_PROTOTYPE);
    assert!(!call.prompt.contains("장소가 문제") && !call.prompt.contains("회원을 돕는다"));
}

/// 프로토타입 단계에서 AI 에 보내는 글에 차례로 있어야 하는 것.
const SENT_IN_PROTOTYPE: [&str; 10] = [
    "프로토타입에 무엇을 담을지",
    "HTML 이나 코드를 대화에 적지 않습니다",
    "[제안] ",
    "# 앱의 이름\n\n독서 모임",
    "# 앞의 문제인식 단계에서 합의한 것\n\n- 날짜가 문제\n\n",
    "# 앞의 문제정의 단계에서 합의한 것\n\n- 모임장을 돕는다\n\n",
    "# 이 단계에서 합의한 것\n\n- 달력 화면\n\n",
    "\n\n- 채팅 화면\n\n",
    "# 지금까지의 대화",
    "<person>\n말\n</person>",
];

#[tokio::test]
async fn refuses_what_is_not_a_proposal_of_this_stage() {
    let talk = Talk::new().await;
    let mine = talk.read("problem").await["messages"][0].clone();
    let elsewhere = talk.hear("definition", "[제안] 다른 단계").await;
    let marked = talk.send("problem", "[제안] 내가 적은 표기").await;
    notices(marked).await;
    let marked = talk.read("problem").await["messages"][1].clone();
    assert_eq!(marked["body"], "[제안] 내가 적은 표기");
    let heard = talk.hear("problem", "[제안] 하나").await;

    let nobody = json!({ "id": 0 });
    let wrong = [(&nobody, 1), (&mine, 1), (&elsewhere, 1), (&marked, 1)];
    let missing = [(&heard, 0), (&heard, 2), (&heard, -1)];
    for (message, no) in wrong.into_iter().chain(missing) {
        let response = talk.agree("problem", message, no).await;
        assert_refused(response, 404, "not_found").await;
    }

    assert!(talk.saved().await.is_empty());
}

#[tokio::test]
async fn the_same_sentence_in_two_answers_makes_two_agreements() {
    let talk = Talk::new().await;
    let (_, first) = talk.agree_all(&["같은 문장"]).await;

    let (heard, both) = talk.agree_all(&["같은 문장"]).await;

    assert_eq!(both.len(), 2);
    assert_eq!(both[0], first[0]);
    assert_eq!(both[1]["message_id"], heard["id"]);
}

/// 이 합의에 딸린 주소를 부르는 모든 방법. 방법, 주소, 본문.
fn every_request(talk: &Talk, kind: &str, agreed: &Value) -> [(Http, String, Value); 5] {
    let of_stage = talk.path(kind, "agreements");
    let one = format!("/instances/{}/agreements/{}", talk.id, agreed["id"]);
    let picked = json!({ "message_id": agreed["message_id"], "proposal_no": 1 });
    [
        (Http::GET, of_stage.clone(), Value::Null),
        (Http::POST, of_stage, picked),
        (Http::PATCH, one.clone(), json!({ "body": "남이 고침" })),
        (Http::PATCH, one.clone(), json!({ "state": "discarded" })),
        (Http::PATCH, one, json!({ "state": "agreed" })),
    ]
}

#[tokio::test]
async fn hides_the_agreements_of_others() {
    let talk = Talk::new().await;
    let other = Account::new(&talk.base).await;
    let visitor = Account::logged_out(&talk.base);

    for kind in ["problem", "prototype"] {
        talk.agree_in(kind).await;
        let before = talk.agreements(kind).await;
        for (http, path, body) in every_request(&talk, kind, &before[0]) {
            let response = other.send(http.clone(), &path, body.clone()).await;
            assert_refused(response, 404, "not_found").await;
            let response = visitor.send(http, &path, body).await;
            assert_refused(response, 401, "not_logged_in").await;
        }
        assert_eq!(talk.agreements(kind).await, before);
    }
}

#[tokio::test]
async fn an_agreement_of_my_other_instance_is_not_found() {
    let talk = Talk::new().await;
    let (_, before) = talk.agree_all(&["하나"]).await;
    let other = create(&talk.account, "다른 앱").await["id"].clone();

    let known = &before[0]["id"];
    for id in [known.to_string(), "0".to_owned(), "abc".to_owned()] {
        let path = format!("/instances/{other}/agreements/{id}");
        let change = json!({ "state": "discarded" });
        let response = talk.account.send(Http::PATCH, &path, change).await;
        assert_refused(response, 404, "not_found").await;
    }

    assert_eq!(talk.agreements("problem").await, before);
}

#[tokio::test]
async fn takes_one_known_change_at_a_time() {
    let talk = Talk::new().await;
    let (_, before) = talk.agree_all(&["하나"]).await;

    for change in [
        json!({}),
        json!({ "body": "둘", "state": "discarded" }),
        json!({ "state": "deleted" }),
    ] {
        let response = talk.change(&before[0]["id"], change).await;
        assert_refused(response, 422, "invalid_request").await;
    }

    assert_eq!(talk.agreements("problem").await, before);
}
