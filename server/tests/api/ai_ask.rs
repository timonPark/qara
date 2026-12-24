use std::iter;
use std::sync::Arc;
use std::time::Duration;

use futures_util::stream::{self, StreamExt};
use qara_server::ai::{
    Adapter, AdapterRequest, Ai, AiOptions, Answer, AnswerPart, ConnectionList, Failure,
    FailureDetail, FailureKind, FakeAi, ListedConnection, Method, Provider, Script, Signal,
    SignalLimits, Signals, Stage,
};
use serde_json::json;
use sqlx::PgPool;
use tokio::time::sleep;

use crate::account::Account;
use crate::ai_connections::{API_KEY, with_secret_key, without_adapter};
use crate::ai_settings::listed;
use crate::server::{migrated_pool, start_with_ai};

/// 이 계정의 번호.
async fn id_of(pool: &PgPool, account: &Account) -> i64 {
    let query = sqlx::query_scalar("SELECT id FROM accounts WHERE email = $1");
    query.bind(&account.email).fetch_one(pool).await.unwrap()
}

/// 키를 저장한 새 계정과, 가짜 AI 를 쓰는 AI 호출.
pub struct Asking {
    pool: PgPool,
    ai: Ai,
    pub account: Account,
    account_id: i64,
}

impl Asking {
    /// 이 가짜 AI 를 부르게 준비한다.
    pub async fn new(fake: &FakeAi) -> Self {
        let fake = Some(fake.clone());
        Self::with(AiOptions {
            fake,
            ..with_secret_key(b'a')
        })
        .await
    }

    /// 이 설정으로 부르게 준비한다.
    pub async fn with(options: AiOptions) -> Self {
        let pool = migrated_pool().await;
        let base = start_with_ai(pool.clone(), with_secret_key(b'a')).await;
        let account = Account::new(&base).await;
        let connection = json!({ "method": "api", "api_key": API_KEY, "model": "my-model" });
        account.save_claude(connection).await;
        let account_id = id_of(&pool, &account).await;
        let ai = Ai::new(pool.clone(), options);
        Self {
            pool,
            ai,
            account,
            account_id,
        }
    }

    /// 이 계정의 번호를 넣어 DB 를 바로 바꾼다.
    pub async fn change_db(&self, query: &'static str) {
        let query = sqlx::query(query).bind(self.account_id);
        query.execute(&self.pool).await.unwrap();
    }

    /// 이 AI 를 고르고, 앞서 저장한 키와 모델 이름을 남긴 채 구독으로 저장한 것으로 만든다.
    pub async fn subscribe_to(&self, provider: &str) {
        for change in [
            "INSERT INTO ai_settings (account_id, provider) VALUES ($1, $2)",
            "INSERT INTO ai_connections (account_id, provider, method, api_key, model)
             SELECT account_id, $2, 'subscription', api_key, model
             FROM ai_connections WHERE account_id = $1",
        ] {
            let change = sqlx::query(change).bind(self.account_id).bind(provider);
            assert_eq!(change.execute(&self.pool).await.unwrap().rows_affected(), 1);
        }
    }

    /// 부르기 시작한다.
    pub async fn start(&self, stage: Stage, prompt: &str) -> Answer {
        let answer = self.ai.ask(self.account_id, stage, prompt).await;
        answer.unwrap()
    }

    /// 끝까지 부르고, 받은 것을 모두 모은다.
    pub async fn ask(&self, stage: Stage, prompt: &str) -> Vec<AnswerPart> {
        self.start(stage, prompt).await.collect().await
    }
}

/// 답의 조각 하나.
pub fn chunk(text: &str) -> AnswerPart {
    AnswerPart::Chunk(text.to_owned())
}

/// 답의 조각들.
pub fn chunks(texts: &[&str]) -> Vec<AnswerPart> {
    texts.iter().map(|text| chunk(text)).collect()
}

/// 이 조각들을 내보내고 실패하는 대본.
pub fn failing(texts: &[&str], failure: Failure) -> Script {
    Script {
        failure: Some(failure),
        ..saying(texts)
    }
}

/// 이 조각들을 내보내고, 풀어 줄 때까지 끝나지 않는 대본.
pub fn holding(texts: &[&str]) -> Script {
    Script {
        hold: true,
        ..saying(texts)
    }
}

/// 이 조각들을 내보내고 끝나는 대본.
pub fn saying(texts: &[&str]) -> Script {
    Script {
        chunks: texts.iter().map(|text| (*text).to_owned()).collect(),
        ..Script::default()
    }
}

#[tokio::test]
async fn passes_the_chunks_in_order_and_then_the_end() {
    let fake = FakeAi::default();
    fake.set_scripts(vec![saying(&["하나", "둘", "셋"])]);

    let answer = Asking::new(&fake).await.ask(Stage::Prd, "질문").await;

    let expected = [chunks(&["하나", "둘", "셋"]), vec![AnswerPart::Done]].concat();
    assert_eq!(answer, expected);
}

/// 받은 키를 그대로 답하는 연결 부품.
struct KeyEcho;

impl Adapter for KeyEcho {
    fn call(&self, request: AdapterRequest) -> Signals {
        let key = request
            .connection
            .api_key
            .map(|key| key.as_str().to_owned());
        let chunk = Signal::Chunk(key.unwrap_or_default());
        stream::iter([chunk, Signal::Done]).boxed()
    }
}

/// 연결 목록에 이 부품 하나만 있는 설정.
fn only(adapter: impl Adapter + 'static) -> AiOptions {
    let line = ListedConnection {
        adapter: Some(Arc::new(adapter)),
        ..listed(Provider::Claude, Method::Api)
    };
    AiOptions {
        connections: ConnectionList::new(vec![line]),
        ..with_secret_key(b'a')
    }
}

#[tokio::test]
async fn gives_the_adapter_the_key_that_was_saved() {
    let asking = Asking::with(only(KeyEcho)).await;

    let answer = asking.ask(Stage::Prd, "질문").await;

    assert_eq!(answer[0], AnswerPart::Chunk(API_KEY.to_owned()));
}

#[tokio::test]
async fn ends_with_the_kind_and_the_detail_of_each_failure() {
    let fake = FakeAi::default();
    let asking = Asking::new(&fake).await;
    for failure in [
        FailureDetail::NoModel.into(),
        FailureKind::CliUnavailable.into(),
        FailureKind::RateLimited.into(),
        FailureKind::Truncated.into(),
        FailureDetail::Timeout.into(),
    ] {
        fake.set_scripts(vec![failing(&["하나"], failure)]);

        let answer = asking.ask(Stage::Prd, "질문").await;

        let expected = [chunks(&["하나"]), vec![AnswerPart::Failed(failure)]].concat();
        assert_eq!(answer, expected);
    }
}

#[tokio::test]
async fn the_detail_decides_the_kind() {
    let failure = Failure::from(FailureDetail::NoApiKey);
    assert_eq!(failure.kind, FailureKind::NotConfigured);
    let failure = Failure::from(FailureDetail::AdapterMissing);
    assert_eq!(failure.kind, FailureKind::Other);
}

#[tokio::test]
async fn each_account_is_called_with_its_own_key() {
    let pool = migrated_pool().await;
    let base = start_with_ai(pool.clone(), with_secret_key(b'a')).await;
    let ai = Ai::new(pool.clone(), only(KeyEcho));
    let mut accounts = Vec::new();
    for key in ["key-of-a", "key-of-b"] {
        let account = Account::new(&base).await;
        let body = json!({ "method": "api", "api_key": key });
        account.save_claude(body).await;
        accounts.push((id_of(&pool, &account).await, key));
    }

    for (account_id, key) in accounts {
        let answer = ai.ask(account_id, Stage::Prd, "질문").await.unwrap();
        let answer: Vec<AnswerPart> = answer.collect().await;
        assert_eq!(answer[0], chunk(key));
    }
}

/// 이 세부 원인의 실패 하나뿐인 답.
fn only_failed(detail: FailureDetail) -> Vec<AnswerPart> {
    vec![AnswerPart::Failed(detail.into())]
}

#[tokio::test]
async fn an_account_without_a_key_does_not_reach_the_adapter() {
    let asking = Asking::with(only(KeyEcho)).await;
    let key = "UPDATE ai_connections SET api_key = NULL WHERE account_id = $1";
    asking.change_db(key).await;
    let answer = asking.ask(Stage::Prd, "질문").await;
    assert_eq!(answer, only_failed(FailureDetail::NoApiKey));

    asking
        .change_db("DELETE FROM ai_connections WHERE account_id = $1")
        .await;
    let answer = asking.ask(Stage::Prd, "질문").await;
    assert_eq!(answer, only_failed(FailureDetail::NoApiKey));
}

#[tokio::test]
async fn says_so_when_the_stored_key_cannot_be_read() {
    for secret_key in [with_secret_key(b'b').secret_key, None] {
        let options = AiOptions {
            secret_key,
            ..only(KeyEcho)
        };
        let answer = Asking::with(options).await.ask(Stage::Prd, "질문").await;
        assert_eq!(answer, only_failed(FailureDetail::ApiKeyUnreadable));
    }
}

#[tokio::test]
async fn a_key_moved_from_another_account_cannot_be_read() {
    let owner = Asking::with(only(KeyEcho)).await;
    let thief = Asking::with(only(KeyEcho)).await;
    let steal = "UPDATE ai_connections SET api_key =
                 (SELECT api_key FROM ai_connections WHERE account_id = $2) WHERE account_id = $1";
    let steal = sqlx::query(steal).bind(thief.account_id);
    let stolen = steal.bind(owner.account_id).execute(&owner.pool).await;
    assert_eq!(stolen.unwrap().rows_affected(), 1);

    let answer = thief.ask(Stage::Prd, "질문").await;

    assert_eq!(answer, only_failed(FailureDetail::ApiKeyUnreadable));
}

#[tokio::test]
async fn a_connection_without_an_adapter_ends_right_away() {
    let asking = Asking::with(without_adapter()).await;

    let answer = asking.ask(Stage::Prd, "질문").await;

    assert_eq!(answer, only_failed(FailureDetail::AdapterMissing));
}

/// 받은 연결의 값을 그대로 답하는 연결 부품.
struct ValueEcho;

impl Adapter for ValueEcho {
    fn call(&self, request: AdapterRequest) -> Signals {
        let method = request.method;
        let values = request.connection;
        let has_key = values.api_key.is_some();
        let text = format!(
            "{method:?} {has_key} {:?} {:?}",
            values.model, values.base_url
        );
        stream::iter([Signal::Chunk(text), Signal::Done]).boxed()
    }
}

/// 이 AI 의 이 방식들만 있고, 받은 값을 그대로 답하는 설정.
fn echoing(provider: Provider, methods: &[Method]) -> AiOptions {
    let line = |method: &Method| ListedConnection {
        adapter: Some(Arc::new(ValueEcho)),
        ..listed(provider, *method)
    };
    AiOptions {
        connections: ConnectionList::new(methods.iter().map(line).collect()),
        ..with_secret_key(b'a')
    }
}

#[tokio::test]
async fn a_subscription_gets_neither_the_key_nor_the_model() {
    let methods = [Method::Api, Method::Subscription];
    let asking = Asking::with(echoing(Provider::Claude, &methods)).await;
    let switch = "UPDATE ai_connections SET method = 'subscription' WHERE account_id = $1";
    let forget = "DELETE FROM ai_connections WHERE account_id = $1";
    for change in [switch, forget] {
        asking.change_db(change).await;
        let answer = asking.ask(Stage::Prd, "질문").await;
        let expected = AnswerPart::Chunk("Subscription false None None".to_owned());
        assert_eq!(answer[0], expected);
    }
}

#[tokio::test]
async fn a_local_model_needs_its_address_and_name() {
    let asking = Asking::with(echoing(Provider::Local, &[Method::Local])).await;
    asking
        .change_db("INSERT INTO ai_settings (account_id, provider) VALUES ($1, 'local')")
        .await;
    let answer = asking.ask(Stage::Prd, "질문").await;
    assert_eq!(answer, only_failed(FailureDetail::NoBaseUrl));

    let address = "INSERT INTO ai_connections (account_id, provider, method, base_url)
                   VALUES ($1, 'local', 'local', 'http://127.0.0.1:1')";
    asking.change_db(address).await;
    let answer = asking.ask(Stage::Prd, "질문").await;
    assert_eq!(answer, only_failed(FailureDetail::NoModel));

    let name = "UPDATE ai_connections SET model = 'm' WHERE account_id = $1 AND provider = 'local'";
    asking.change_db(name).await;
    let answer = asking.ask(Stage::Prd, "질문").await;
    let expected = r#"Local false Some("m") Some("http://127.0.0.1:1")"#;
    assert_eq!(answer[0], AnswerPart::Chunk(expected.to_owned()));
}

/// 한도 시간이 이것인 가짜 AI 를 부르고, 받은 것을 모두 모은다.
async fn ask_within(first_ms: u64, between_ms: u64, script: Script) -> Vec<AnswerPart> {
    let fake = FakeAi::with_limits(SignalLimits {
        first: Duration::from_millis(first_ms),
        between: Duration::from_millis(between_ms),
    });
    fake.set_scripts(vec![script]);
    let asking = Asking::new(&fake).await;
    asking.ask(Stage::Prd, "질문").await
}

#[tokio::test]
async fn stops_the_adapter_when_time_is_up() {
    let wait = Duration::from_millis(50);
    let fake = FakeAi::with_limits(SignalLimits {
        first: wait,
        between: wait,
    });
    fake.set_scripts(vec![holding(&["하나"])]);

    let answer = Asking::new(&fake).await.ask(Stage::Prd, "질문").await;

    assert_eq!(answer[1..], only_failed(FailureDetail::Timeout));
    assert!(fake.calls()[0].stopped);
}

/// 첫 조각까지 300ms, 그 뒤로 100ms 씩 걸리는 대본.
fn slow_start() -> Script {
    Script {
        first_delay_ms: 300,
        interval_ms: 100,
        ..saying(&["하나", "둘", "셋", "넷"])
    }
}

#[tokio::test]
async fn gives_up_when_the_first_signal_is_late() {
    let answer = ask_within(150, 5_000, slow_start()).await;
    assert_eq!(answer, only_failed(FailureDetail::Timeout));
}

#[tokio::test]
async fn gives_up_when_the_next_signal_is_late() {
    let answer = ask_within(5_000, 50, slow_start()).await;
    let expected = [chunks(&["하나"]), only_failed(FailureDetail::Timeout)].concat();
    assert_eq!(answer, expected);
}

#[tokio::test]
async fn goes_on_as_long_as_each_signal_is_in_time() {
    let answer = ask_within(500, 250, slow_start()).await;
    let expected = [chunks(&["하나", "둘", "셋", "넷"]), vec![AnswerPart::Done]].concat();
    assert_eq!(answer, expected);
}

/// 50ms 마다 신호를 하나씩 보내는 연결 부품. 한도 시간은 신호 사이보다 길고 모두 더한 것보다 짧다.
struct Ticking(fn() -> Vec<Signal>);

impl Adapter for Ticking {
    fn limits(&self) -> SignalLimits {
        SignalLimits {
            first: Duration::from_millis(150),
            between: Duration::from_millis(150),
        }
    }

    fn call(&self, _: AdapterRequest) -> Signals {
        let tick = async |signal| {
            sleep(Duration::from_millis(50)).await;
            signal
        };
        stream::iter((self.0)()).then(tick).boxed()
    }
}

#[tokio::test]
async fn a_sign_of_life_restarts_the_clock_and_is_not_shown() {
    let signals = || {
        let alive = iter::repeat_with(|| Signal::Alive).take(5);
        alive.chain([Signal::Done]).collect()
    };
    let asking = Asking::with(only(Ticking(signals))).await;

    let answer = asking.ask(Stage::Prd, "질문").await;

    assert_eq!(answer, [AnswerPart::Done]);
}

#[tokio::test]
async fn an_answer_cut_off_without_an_end_is_a_failure() {
    let signals = || vec![Signal::Chunk("하나".to_owned())];
    let asking = Asking::with(only(Ticking(signals))).await;

    let answer = asking.ask(Stage::Prd, "질문").await;

    let failed = AnswerPart::Failed(FailureKind::Other.into());
    assert_eq!(answer, [chunks(&["하나"]), vec![failed]].concat());
}
