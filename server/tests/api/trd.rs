//! 다섯 질문에 답하고 PRD 를 분석해 TRD 안 3종을 받는 것.
use std::time::Duration;

use qara_server::ai::{FailureKind, Script};
use reqwest::{Method as Http, Response};
use serde_json::{Value, json};
use tokio::time::sleep;

use crate::account::Account;
use crate::ai_ask::{failing, holding, saying};
use crate::client::assert_refused;
use crate::conversation::{Talk, assert_in_order, notices};
use crate::feedback::failed_as;
use crate::prd::PRD;
use crate::prd_feedback::prd_saying;

/// 후보인 기술 하나.
fn known(name: &str) -> Value {
    json!({ "candidate": name, "name": name, "from_user": false })
}

/// AI 가 보낸 안 하나. 웹 화면에 이 서버와 이 기본 저장소를 쓴다.
fn option(name: &str, server: &str, storage: &str) -> Value {
    json!({
        "name": name,
        "composition": {
            "screen": known("React + Vite"),
            "mobile": [],
            "server": [known(server)],
            "base_storage": known(storage),
            "extra_storages": [],
            "others": [],
        },
    })
}

/// 점검에 걸리지 않는 안 3종. 둘째 안에는 추가 저장소가 있다.
fn three_options() -> Value {
    let mut second = option("균형형", "TypeScript / NestJS", "PostgreSQL");
    let mut cache = known("Redis");
    cache["reason"] = json!("같은 달력을 자주 읽어서");
    second["composition"]["extra_storages"] = json!([cache]);
    json!([
        option("빠른 출시형", "Python / FastAPI", "SQLite"),
        second,
        option("확장형", "Go / Gin", "PostgreSQL"),
    ])
}

/// 이 안들을 담은 AI 의 답.
fn answer_of(options: &Value) -> String {
    json!({ "options": options }).to_string()
}

impl Talk {
    /// 이 답들로 분석을 시작해 달라고 한다.
    async fn ask_to_analyze(&self, answers: Value) -> Response {
        let path = format!("/instances/{}/trd/analyses", self.id);
        self.account.send(Http::POST, &path, answers).await
    }

    /// AI 가 이 안들로 답할 때 분석하고, 마지막 알림을 돌려준다.
    async fn analyze(&self, answers: Value, options: &Value) -> (String, Value) {
        self.fake.set_scripts(vec![saying(&[&answer_of(options)])]);
        let all = notices(self.ask_to_analyze(answers).await).await;
        all.last().unwrap().clone()
    }

    /// DB 에 저장된 분석들. 먼저 한 것부터다.
    async fn saved_analyses(&self) -> Vec<Value> {
        let select = "SELECT to_jsonb(trd_analyses)::text FROM trd_analyses
                      WHERE instance_id = $1 ORDER BY id";
        let select = sqlx::query_scalar(select).bind(self.id);
        let rows: Vec<String> = select.fetch_all(&self.pool).await.unwrap();
        let read = |row: &String| serde_json::from_str(row).unwrap();
        rows.iter().map(read).collect()
    }

    /// DB 에 저장된 이 분석의 안들. 순서대로다.
    async fn saved_options(&self, analysis: &Value) -> Vec<Value> {
        let select = "SELECT to_jsonb(trd_options)::text FROM trd_options
                      WHERE analysis_id = $1 ORDER BY position";
        let select = sqlx::query_scalar(select).bind(analysis["id"].as_i64());
        let rows: Vec<String> = select.fetch_all(&self.pool).await.unwrap();
        let read = |row: &String| serde_json::from_str(row).unwrap();
        rows.iter().map(read).collect()
    }

    /// 이 인스턴스의 PRD 의 최신 버전의 줄 번호.
    async fn prd_version_id(&self) -> i64 {
        let select = "SELECT versions.id FROM versions JOIN stages ON stages.id = stage_id
                      WHERE instance_id = $1 AND kind = 'prd' ORDER BY number DESC LIMIT 1";
        let select = sqlx::query_scalar(select).bind(self.id);
        select.fetch_one(&self.pool).await.unwrap()
    }

    /// TRD 단계에서 하는 분석을 이어 보거나 멈춘다.
    async fn analyzing(&self, http: Http) -> Response {
        let path = self.path("trd", "making");
        self.account.send(http, &path, Value::Null).await
    }
}

#[tokio::test]
async fn there_is_nothing_to_watch_or_stop_before_the_analysis() {
    let talk = Talk::new().await;

    for http in [Http::GET, Http::DELETE] {
        assert_eq!(talk.analyzing(http).await.status(), 204);
    }
}

#[tokio::test]
async fn saves_one_analysis_and_three_options_even_without_any_answer() {
    let talk = Talk::with_confirmed_prd().await;

    let end = talk.analyze(json!({}), &three_options()).await;

    assert_eq!(end.0, "done");
    let analyses = talk.saved_analyses().await;
    let [analysis] = analyses.as_slice() else {
        panic!("{analyses:?}");
    };
    assert_eq!(analysis["prd_version_id"], talk.prd_version_id().await);
    for empty in ["target", "builder", "scale", "priority", "required_tech"] {
        assert_eq!(analysis[empty], Value::Null, "{empty}");
    }
    let ones = json!({
        "requirements": 1, "speed": 1, "familiarity": 1,
        "maintenance": 1, "scalability": 1, "security_cost": 1,
    });
    assert_eq!(analysis["weights"], ones);
}

#[tokio::test]
async fn keeps_the_compositions_in_order_and_leaves_the_rest_for_later() {
    let talk = Talk::with_confirmed_prd().await;
    let sent = three_options();

    talk.analyze(json!({}), &sent).await;

    let analysis = talk.saved_analyses().await.pop().unwrap();
    let saved = talk.saved_options(&analysis).await;
    assert_eq!(saved.len(), 3);
    for (index, option) in saved.iter().enumerate() {
        assert_eq!(option["position"], index + 1);
        assert_eq!(option["name"], sent[index]["name"]);
        assert_eq!(option["composition"], sent[index]["composition"]);
        let rest = ["scores", "total", "missing", "body"].map(|name| option[name].clone());
        assert_eq!(json!(rest), json!([{}, 0.0, null, ""]));
    }
}

/// 다섯 가지를 모두 답한 것. 적은 기술은 후보가 아니라서, 안에 없으면 점검에 걸린다.
fn all_answers(required_tech: &str) -> Value {
    json!({
        "target": "web", "builder": "solo", "scale": "medium",
        "priority": "security_cost", "required_tech": required_tech,
    })
}

#[tokio::test]
async fn keeps_the_answers_as_they_were_given() {
    let talk = Talk::with_confirmed_prd().await;
    let answers = all_answers("  아직 모르겠어요\n");

    talk.analyze(answers.clone(), &three_options()).await;

    let analysis = talk.saved_analyses().await.pop().unwrap();
    for (question, answer) in answers.as_object().unwrap() {
        assert_eq!(&analysis[question], answer);
    }
}

#[tokio::test]
async fn sends_the_ai_every_candidate_every_answer_and_the_prd() {
    let talk = Talk::with_confirmed_prd().await;

    let answers = all_answers("아직 모르겠어요");
    talk.analyze(answers, &three_options()).await;

    let call = talk.fake.calls().pop().unwrap();
    assert_eq!(json!(call.stage), "trd");
    let sent = [
        "`Java / Spring Boot`: 결재",
        "`InfluxDB`",
        "만드나요: 웹\n",
        "혼자, AI 코딩 도구와 함께",
        "수백~수천 명",
        "보안과 비용",
        "아직 모르겠어요",
        PRD,
    ];
    assert_in_order(&call.prompt, &sent);
}

#[tokio::test]
async fn tells_the_ai_which_questions_were_not_answered() {
    let talk = Talk::with_confirmed_prd().await;

    let answers = json!({ "scale": "large" });
    talk.analyze(answers, &three_options()).await;

    let prompt = talk.fake.calls().pop().unwrap().prompt;
    let empty = "답하지 않음";
    assert_in_order(&prompt, &[empty, empty, "그보다 많음", empty, empty]);
}

#[tokio::test]
async fn a_blank_technology_is_not_an_answer() {
    let talk = Talk::with_confirmed_prd().await;

    talk.analyze(json!({ "required_tech": " \n " }), &three_options())
        .await;

    let analysis = talk.saved_analyses().await.pop().unwrap();
    assert_eq!(analysis["required_tech"], Value::Null);
}

#[tokio::test]
async fn refuses_an_unknown_answer_and_a_technology_that_is_too_long() {
    let talk = Talk::with_confirmed_prd().await;
    let calls = talk.fake.calls().len();
    for question in ["target", "builder", "scale", "priority"] {
        let response = talk.ask_to_analyze(json!({ question: "unknown" })).await;
        assert_refused(response, 400, "unknown_answer").await;
    }

    let long = json!({ "required_tech": "가".repeat(201) });
    let response = talk.ask_to_analyze(long).await;

    assert_refused(response, 400, "required_tech_too_long").await;
    assert_eq!(talk.fake.calls().len(), calls);
    let longest = json!({ "required_tech": "가".repeat(200) });
    assert_eq!(talk.analyze(longest, &three_options()).await.0, "done");
}

#[tokio::test]
async fn refuses_to_analyze_while_the_prd_is_not_confirmed() {
    let talk = Talk::with_first_prd().await;
    let calls = talk.fake.calls().len();

    let response = talk.ask_to_analyze(json!({})).await;

    assert_refused(response, 409, "not_ready").await;
    assert_eq!(talk.fake.calls().len(), calls);
    assert!(talk.saved_analyses().await.is_empty());
}

#[tokio::test]
async fn hides_the_analysis_of_other_accounts() {
    let talk = Talk::with_confirmed_prd().await;
    let other = Account::new(&talk.base).await;
    let visitor = Account::logged_out(&talk.base);
    let path = format!("/instances/{}/trd/analyses", talk.id);
    let read = format!("/instances/{}/trd", talk.id);

    for (account, address) in [(&other, read.as_str()), (&talk.account, "/instances/0/trd")] {
        let response = account.send(Http::GET, address, Value::Null).await;
        assert_refused(response, 404, "not_found").await;
    }
    let response = other.send(Http::POST, &path, json!({})).await;
    assert_refused(response, 404, "not_found").await;
    let missing = "/instances/9223372036854775807/trd/analyses";
    let response = talk.account.send(Http::POST, missing, json!({})).await;
    assert_refused(response, 404, "not_found").await;
    let response = visitor.send(Http::POST, &path, json!({})).await;
    assert_refused(response, 401, "not_logged_in").await;

    assert!(talk.saved_analyses().await.is_empty());
}

/// 둘째 안의 구성에서 이 자리를 이것으로 바꾼 안 3종.
fn with_second(seat: &str, technologies: Value) -> Value {
    let mut options = three_options();
    options[1]["composition"][seat] = technologies;
    options
}

/// 기본 저장소의 칸이 아예 없는 안 3종.
fn without_base_storage() -> Value {
    let mut options = three_options();
    let second = options[1]["composition"].as_object_mut().unwrap();
    second.remove("base_storage");
    options
}

/// 셋째 안의 구성이 첫째 안과 같은 안 3종. 이름은 다르다.
fn with_same_compositions() -> Value {
    let mut options = three_options();
    options[2]["composition"] = options[0]["composition"].clone();
    options
}

/// 저장하면 안 되는 안들. 다시 부탁할 때 적는 까닭, 무엇을 만드는지의 답, AI 가 보낸 안들이다.
type Unfit = (&'static str, &'static str, Value);

/// 안의 수나 저장소가 틀린 안들.
fn unfit_storages() -> Vec<Unfit> {
    let options = three_options();
    let two = json!([known("PostgreSQL"), known("MySQL")]);
    let empty = with_second("base_storage", Value::Null);
    let no_reason = with_second("extra_storages", json!([known("Redis")]));
    vec![
        ("안이 정확히 셋", "web", json!([options[0], options[1]])),
        ("정해진 모양의 JSON", "web", without_base_storage()),
        ("정해진 모양의 JSON", "web", empty),
        (
            "정해진 모양의 JSON",
            "web",
            with_second("base_storage", two),
        ),
        ("reason 이 없는", "web", no_reason),
    ]
}

/// 기본 저장소가 아닌 것이 그 자리에 있거나, 추가 저장소에 기본 저장소가 또 있는 안들.
fn unfit_bases() -> Vec<Unfit> {
    let not_base = with_second("base_storage", known("Redis"));
    let mut second_base = known("MySQL");
    second_base["reason"] = json!("나눠 둡니다");
    let two_bases = with_second("extra_storages", json!([second_base]));
    vec![
        ("기본 저장소의 후보가 아닌", "web", not_base),
        ("extra_storages 에 기본 저장소", "web", two_bases),
    ]
}

/// 이름을 쓸 수 없는 안들.
fn unfit_names() -> Vec<Unfit> {
    let named = |name: String| {
        let mut options = three_options();
        options[1]["name"] = json!(name);
        ("name 이 비었거나", "web", options)
    };
    vec![named("  ".to_owned()), named("가".repeat(41))]
}

/// 그 밖의 자리가 틀렸거나 서로 같은 안들.
fn unfit_seats() -> Vec<Unfit> {
    let spark = with_second("server", json!([known("Python / PySpark")]));
    let unknown = json!([{ "candidate": null, "name": "Gleam", "from_user": false }]);
    vec![
        ("PySpark 뿐인", "web", spark),
        ("screen 이 없는", "web", with_second("screen", Value::Null)),
        ("mobile 이 빈", "mobile", three_options()),
        ("mobile 이 빈", "both", three_options()),
        ("후보도 아니고", "web", with_second("server", unknown)),
        ("구성이 같은", "web", with_same_compositions()),
    ]
}

#[tokio::test]
async fn asks_once_more_and_then_gives_up_when_the_options_are_unfit() {
    let talk = Talk::with_confirmed_prd().await;
    for (why, target, options) in [
        unfit_storages(),
        unfit_bases(),
        unfit_names(),
        unfit_seats(),
    ]
    .concat()
    {
        let calls = talk.fake.calls().len();

        let end = talk.analyze(json!({ "target": target }), &options).await;

        assert_eq!(end, failed_as("bad_format"), "{why}");
        assert_eq!(talk.fake.calls().len(), calls + 2, "{why}");
        let again = talk.fake.calls().pop().unwrap().prompt;
        assert!(again.contains(why), "{why}:\n{again}");
        assert!(talk.saved_analyses().await.is_empty(), "{why}");
    }
}

#[tokio::test]
async fn the_second_answer_is_kept_when_it_passes_the_check() {
    let talk = Talk::with_confirmed_prd().await;
    let fixed = Script {
        contains: Some("server 가 Python / PySpark 뿐인".to_owned()),
        ..saying(&[&answer_of(&three_options())])
    };
    let only_spark = with_second("server", json!([known("Python / PySpark")]));
    let broken = saying(&[&answer_of(&only_spark)]);
    talk.fake.set_scripts(vec![fixed, broken]);

    let all = notices(talk.ask_to_analyze(json!({})).await).await;

    assert_eq!(all.last().unwrap().0, "done");
    assert_eq!(talk.saved_analyses().await.len(), 1);
}

/// 사용자가 적은, 후보가 아닌 기술 하나.
fn written(name: &str) -> Value {
    json!({ "candidate": null, "name": name, "from_user": true })
}

/// 세 안의 이 자리를 이것으로 바꾼다.
fn with_every(mut options: Value, seat: &str, technologies: &Value) -> Value {
    for option in options.as_array_mut().unwrap() {
        option["composition"][seat] = technologies.clone();
    }
    options
}

#[tokio::test]
async fn a_technology_i_wrote_is_kept_in_every_option_even_if_it_is_not_a_candidate() {
    let talk = Talk::with_confirmed_prd().await;
    let gleam = json!([written("Gleam")]);
    let options = with_every(three_options(), "others", &gleam);

    let answers = json!({ "required_tech": "gleam 을 써 봤어요" });
    let end = talk.analyze(answers, &options).await;

    assert_eq!(end.0, "done");
    let analysis = talk.saved_analyses().await.pop().unwrap();
    for option in talk.saved_options(&analysis).await {
        assert_eq!(option["composition"]["others"], gleam);
    }
}

/// 사용자가 적은 기술을 잘못 다룬 안들. 다시 부탁할 때 적는 까닭, 사용자가 적은 글, AI 가 보낸 안들이다.
fn unfit_from_user() -> [Unfit; 4] {
    let with_others = |others: Value| with_every(three_options(), "others", &others);
    let with_gleam = with_others(json!([written("Gleam")]));
    let mut missing_one = with_gleam.clone();
    missing_one[2]["composition"]["others"] = json!([]);
    [
        ("세 안에 똑같이", "Gleam", missing_one),
        (
            "후보도 아니고",
            "Gleam",
            with_others(json!([written("Zig")])),
        ),
        ("후보도 아니고", "  ", with_gleam),
        (
            "사용자가 적지 않은",
            "Gleam",
            with_others(json!([known("Redis")])),
        ),
    ]
}

/// 이름이 빈 기술을 사용자가 적은 것이라고 한 안들.
fn with_unnamed() -> Unfit {
    let unnamed = json!([written("")]);
    let options = with_every(three_options(), "others", &unnamed);
    ("후보도 아니고", "Gleam", options)
}

#[tokio::test]
async fn refuses_options_that_treat_what_i_wrote_differently() {
    let talk = Talk::with_confirmed_prd().await;
    for (why, required_tech, options) in unfit_from_user().into_iter().chain([with_unnamed()]) {
        let answers = json!({ "required_tech": required_tech });

        let end = talk.analyze(answers, &options).await;

        assert_eq!(end, failed_as("bad_format"), "{why}");
        let again = talk.fake.calls().pop().unwrap().prompt;
        assert!(again.contains(why), "{why}:\n{again}");
    }
    assert!(talk.saved_analyses().await.is_empty());
}

/// 사용자가 적은 후보 둘을 하나는 기본 저장소에, 하나는 `others` 에 넣은 안 3종.
fn with_two_storages(base: &str, other: &str) -> Value {
    let mine = |name: &str| json!({ "candidate": name, "name": name, "from_user": true });
    let mut options = with_every(three_options(), "base_storage", &mine(base));
    options = with_every(options, "others", &json!([mine(other)]));
    options
}

#[tokio::test]
async fn the_storage_i_wrote_first_takes_the_seat() {
    let talk = Talk::with_confirmed_prd().await;
    let answers = json!({ "required_tech": "MySQL, PostgreSQL" });

    let wrong = with_two_storages("PostgreSQL", "MySQL");
    let end = talk.analyze(answers.clone(), &wrong).await;
    assert_eq!(end, failed_as("bad_format"));
    let again = talk.fake.calls().pop().unwrap().prompt;
    assert!(again.contains("가장 먼저 적은 기술이 들어 있지 않습니다"));

    let right = with_two_storages("MySQL", "PostgreSQL");
    assert_eq!(talk.analyze(answers, &right).await.0, "done");
    let analysis = talk.saved_analyses().await.pop().unwrap();
    for option in talk.saved_options(&analysis).await {
        assert_eq!(option["composition"]["base_storage"]["name"], "MySQL");
        assert_eq!(option["composition"]["others"][0]["name"], "PostgreSQL");
    }
}

#[tokio::test]
async fn a_candidate_is_kept_under_its_own_name() {
    let talk = Talk::with_confirmed_prd().await;
    let called = [
        json!({ "candidate": "PostgreSQL", "name": "Postgres 17", "from_user": false }),
        json!({ "candidate": null, "name": "PostgreSQL", "from_user": false }),
    ];
    for name in called {
        let options = with_second("base_storage", name);
        let chatty = format!("추천입니다.\n```json\n{}\n```", answer_of(&options));
        talk.fake.set_scripts(vec![saying(&[&chatty])]);

        let all = notices(talk.ask_to_analyze(json!({})).await).await;

        assert_eq!(all.last().unwrap().0, "done");
        let analysis = talk.saved_analyses().await.pop().unwrap();
        let second = &talk.saved_options(&analysis).await[1];
        assert_eq!(second["composition"]["base_storage"], known("PostgreSQL"));
    }
}

impl Talk {
    /// 지금의 분석을 읽는다.
    async fn read_trd(&self) -> Value {
        let path = format!("/instances/{}/trd", self.id);
        let response = self.account.send(Http::GET, &path, Value::Null).await;
        assert_eq!(response.status(), 200);
        response.json().await.unwrap()
    }
}

#[tokio::test]
async fn reads_the_answers_and_the_options_of_the_last_analysis() {
    let talk = Talk::with_confirmed_prd().await;
    let nothing = json!({ "can_analyze": true, "analyzing": false, "analysis": null });
    assert_eq!(talk.read_trd().await, nothing);
    talk.analyze(json!({}), &three_options()).await;
    let answers = all_answers("아직 모르겠어요");
    let mut sent = three_options();
    sent[0]["name"] = json!("새 안");

    talk.analyze(answers.clone(), &sent).await;

    let analysis = &talk.read_trd().await["analysis"];
    assert_eq!(analysis["answers"], answers);
    let prd = json!([analysis["prd_version"], analysis["prd_changed"]]);
    assert_eq!(prd, json!([1, false]));
    for (index, option) in sent.as_array_mut().unwrap().iter_mut().enumerate() {
        option["position"] = json!(index + 1);
    }
    assert_eq!(analysis["options"], sent);
}

impl Talk {
    /// PRD 를 피드백으로 고쳐 새 버전을 만든다.
    async fn write_next_prd(&self) {
        let end = self.revise_prd("줄여 주세요", &prd_saying("짧은")).await;
        assert_eq!(end.0, "done");
    }
}

#[tokio::test]
async fn a_new_prd_version_makes_the_analysis_old_and_marks_the_stage() {
    let talk = Talk::with_confirmed_prd().await;
    talk.analyze(json!({}), &three_options()).await;
    assert_eq!(talk.saved_stage("trd").await, (None, false, None));

    talk.write_next_prd().await;

    let analysis = talk.read_trd().await["analysis"].clone();
    let prd = json!([analysis["prd_version"], analysis["prd_changed"]]);
    assert_eq!(prd, json!([1, true]));
    let marked = (None, true, Some("prd:version".to_owned()));
    assert_eq!(talk.saved_stage("trd").await, marked);
}

#[tokio::test]
async fn analyzing_the_new_prd_clears_the_mark() {
    let talk = Talk::with_confirmed_prd().await;
    talk.analyze(json!({}), &three_options()).await;
    talk.write_next_prd().await;
    assert_eq!(talk.confirm("prd").await.status(), 200);

    talk.analyze(json!({}), &three_options()).await;

    let analysis = talk.read_trd().await["analysis"].clone();
    let prd = json!([analysis["prd_version"], analysis["prd_changed"]]);
    assert_eq!(prd, json!([2, false]));
    assert_eq!(talk.saved_stage("trd").await, (None, false, None));
    assert_eq!(talk.saved_analyses().await.len(), 2);
}

impl Talk {
    /// 분석을 시작해, AI 가 이 안들을 답하는 도중에 멈춰 둔다.
    async fn hold_analysis(&self, options: &Value) -> Response {
        let calls = self.fake.calls().len();
        self.fake.set_scripts(vec![holding(&[&answer_of(options)])]);
        let started = self.ask_to_analyze(json!({})).await;
        assert_eq!(started.status(), 200);
        while self.fake.calls().len() == calls {
            sleep(Duration::from_millis(10)).await;
        }
        started
    }
}

#[tokio::test]
async fn an_analysis_of_a_prd_that_changed_meanwhile_is_kept_as_an_old_one() {
    let talk = Talk::with_confirmed_prd().await;
    let started = talk.hold_analysis(&three_options()).await;
    let old = talk.prd_version_id().await;
    // 다른 대본을 넣으면 멈춰 둔 답도 이어지므로, PRD 는 DB 에서 바꾼다.
    let insert = "INSERT INTO versions (stage_id, number, body)
                  SELECT stage_id, 2, body FROM versions WHERE id = $1";
    let insert = sqlx::query(insert).bind(old);
    insert.execute(&talk.pool).await.unwrap();

    talk.fake.release();

    assert_eq!(notices(started).await.pop().unwrap().0, "done");
    let analysis = talk.read_trd().await["analysis"].clone();
    assert_eq!(analysis["prd_changed"], true);
    let marked = (None, true, Some("prd:version".to_owned()));
    assert_eq!(talk.saved_stage("trd").await, marked);
}

/// AI 호출이 실패하는 종류와, 알림에 실리는 이름.
const FAILURES: [(FailureKind, &str); 5] = [
    (FailureKind::NotConfigured, "not_configured"),
    (FailureKind::CliUnavailable, "cli_unavailable"),
    (FailureKind::RateLimited, "rate_limited"),
    (FailureKind::Truncated, "truncated"),
    (FailureKind::Other, "other"),
];

#[tokio::test]
async fn a_failed_call_is_not_repeated_and_keeps_the_analysis_before_it() {
    let talk = Talk::with_confirmed_prd().await;
    talk.analyze(json!({}), &three_options()).await;
    let before = talk.read_trd().await;
    for (kind, name) in FAILURES {
        let calls = talk.fake.calls().len();
        let script = failing(&[&answer_of(&three_options())], kind.into());
        talk.fake.set_scripts(vec![script]);

        let all = notices(talk.ask_to_analyze(json!({})).await).await;

        assert_eq!(all.last().unwrap(), &failed_as(name));
        assert_eq!(talk.fake.calls().len(), calls + 1);
        assert_eq!(talk.read_trd().await, before);
    }
}

#[tokio::test]
async fn refuses_a_second_analysis_while_one_is_running() {
    let talk = Talk::with_confirmed_prd().await;
    let started = talk.hold_analysis(&three_options()).await;

    assert_eq!(talk.read_trd().await["analyzing"], true);
    assert_refused(talk.ask_to_analyze(json!({})).await, 409, "busy").await;

    talk.fake.release();
    assert_eq!(notices(started).await.pop().unwrap().0, "done");
    assert_eq!(talk.saved_analyses().await.len(), 1);
}

#[tokio::test]
async fn leaving_the_screen_does_not_end_the_analysis() {
    let talk = Talk::with_confirmed_prd().await;
    drop(talk.hold_analysis(&three_options()).await);
    // 끊긴 것을 서버가 알아차릴 시간을 준다.
    sleep(Duration::from_millis(300)).await;
    let watched = talk.analyzing(Http::GET).await;

    talk.fake.release();

    let seen = notices(watched).await;
    let analyzing = json!({ "step": "analyzing", "done": 0, "total": 1, "basis": "analysis" });
    assert_eq!(seen[0], ("progress".to_owned(), analyzing));
    assert_eq!(seen.last().unwrap().0, "done");
    assert_eq!(talk.saved_analyses().await.len(), 1);
}

#[tokio::test]
async fn stopping_leaves_nothing_and_does_not_ask_again() {
    let talk = Talk::with_confirmed_prd().await;
    // 이 답은 점검에 걸려, 멈추지 않았으면 한 번 더 부른다.
    let started = talk.hold_analysis(&json!([])).await;
    let calls = talk.fake.calls().len();

    assert_eq!(talk.analyzing(Http::DELETE).await.status(), 204);

    assert!(talk.fake.calls().last().unwrap().stopped);
    assert_eq!(notices(started).await.pop().unwrap().0, "stopped");
    assert_eq!(talk.fake.calls().len(), calls);
    let nothing = json!({ "can_analyze": true, "analyzing": false, "analysis": null });
    assert_eq!(talk.read_trd().await, nothing);
}

impl Talk {
    /// 프로토타입의 새 버전이 생긴 것처럼 PRD 에 다시 확인을 표시한다.
    async fn mark_prd(&self) {
        let update = "UPDATE stages SET needs_recheck = true, recheck_reason = 'prototype:version'
                      WHERE instance_id = $1 AND kind = 'prd'";
        let update = sqlx::query(update).bind(self.id);
        update.execute(&self.pool).await.unwrap();
    }
}

#[tokio::test]
async fn an_analysis_is_old_while_its_prd_waits_for_a_recheck() {
    let talk = Talk::with_confirmed_prd().await;
    talk.analyze(json!({}), &three_options()).await;

    talk.mark_prd().await;

    let trd = talk.read_trd().await;
    assert_eq!(trd["can_analyze"], false);
    assert_eq!(trd["analysis"]["prd_changed"], true);
    assert_eq!(talk.confirm("prd").await.status(), 200);
    let trd = talk.read_trd().await;
    assert_eq!(trd["can_analyze"], true);
    assert_eq!(trd["analysis"]["prd_changed"], false);
}

#[tokio::test]
async fn a_recheck_of_the_prd_during_the_first_analysis_reaches_the_trd() {
    let talk = Talk::with_confirmed_prd().await;
    let started = talk.hold_analysis(&three_options()).await;
    talk.mark_prd().await;

    talk.fake.release();

    assert_eq!(notices(started).await.pop().unwrap().0, "done");
    let marked = (None, true, Some("prototype:version".to_owned()));
    assert_eq!(talk.saved_stage("trd").await, marked);
}
