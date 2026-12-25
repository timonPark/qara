//! Claude API 연결 부품. 본보기 출력은 `docs/qara-ai-connection.md` 5.4 에 있다.
use std::future::ready;
use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use qara_server::ai::{
    Adapter, AdapterRequest, AiOptions, AnswerPart, ApiAccess, ApiKey, ConnectionList,
    ConnectionValues, FailureDetail, Level, Method, Provider, Signal, SignalLimits, Signals, Stage,
};
use serde_json::{Value, json};
use tokio::time::timeout;

use crate::ai_ask::{Asking, chunk, chunks};
use crate::ai_connections::{API_KEY, with_secret_key};
use crate::ai_server::{AiServer, Received, Reply};
use crate::claude_failures::piece_then;

/// 온전히 끝나는 답.
const SUCCESS: &str = r#"event: message_start
data: {"type": "message_start", "message": {"id": "msg_1", "type": "message", "role": "assistant", "content": [], "model": "claude-opus-5-6", "stop_reason": null, "stop_sequence": null, "usage": {"input_tokens": 25, "output_tokens": 1}}}

event: ping
data: {"type": "ping"}

event: content_block_delta
data: {"type": "content_block_delta", "index": 0, "delta": {"type": "thinking_delta", "thinking": ""}}

event: content_block_delta
data: {"type": "content_block_delta", "index": 1, "delta": {"type": "text_delta", "text": "Hello"}}

event: content_block_delta
data: {"type": "content_block_delta", "index": 1, "delta": {"type": "text_delta", "text": " 세상"}}

event: message_delta
data: {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence":null}, "usage": {"output_tokens": 15}}

event: message_stop
data: {"type": "message_stop"}

"#;

/// 실제 Claude 대신 이 서버를 부르는 설정.
fn calling(server: &AiServer) -> AiOptions {
    let access = ApiAccess::test_server(&server.url).unwrap();
    AiOptions {
        connections: ConnectionList::calling(access),
        ..with_secret_key(b'a')
    }
}

/// 이 답을 하는 서버를 한 번 부르고, 받은 것을 모두 모은다. 끝나지 않으면 실패한다.
pub async fn ask(server: &AiServer) -> Vec<AnswerPart> {
    let asking = Asking::with(calling(server)).await;
    let answer = asking.ask(Stage::Prd, "질문");
    timeout(Duration::from_secs(5), answer).await.unwrap()
}

#[tokio::test]
async fn passes_the_text_in_order_and_then_the_end() {
    let server = AiServer::start(Reply::new(200, SUCCESS)).await;

    let answer = ask(&server).await;

    assert_eq!(
        answer,
        [chunks(&["Hello", " 세상"]), vec![AnswerPart::Done]].concat()
    );
}

/// 이 부름을 받은 서버가 받은 하나뿐인 요청.
pub fn only_request(server: &AiServer) -> Received {
    let requests = server.requests();
    assert_eq!(requests.len(), 1);
    requests[0].clone()
}

#[tokio::test]
async fn sends_the_saved_key_and_model_in_the_shape_of_the_api() {
    let server = AiServer::start(Reply::new(200, SUCCESS)).await;

    ask(&server).await;

    let request = only_request(&server);
    assert_eq!(request.path, "/v1/messages");
    assert_eq!(request.headers["x-api-key"], API_KEY);
    assert_eq!(request.headers["anthropic-version"], "2026-10-21");
    assert_eq!(request.headers["content-type"], "application/json");
    let expected = json!({
        "model": "my-model",
        "max_tokens": 128_000,
        "stream": true,
        "output_config": { "effort": "medium" },
        "messages": [{ "role": "user", "content": "질문" }],
    });
    assert_eq!(request.body, expected);
}

#[tokio::test]
async fn uses_the_default_model_when_none_is_saved() {
    let server = AiServer::start(Reply::new(200, SUCCESS)).await;
    let asking = Asking::with(calling(&server)).await;
    let forget = "UPDATE ai_connections SET model = NULL WHERE account_id = $1";
    asking.change_db(forget).await;

    asking.ask(Stage::Prd, "질문").await;

    let body = only_request(&server).body;
    assert_eq!(body["model"], "claude-opus-5-6");
    assert_eq!(body["max_tokens"], 128_000);
}

/// 이 답변 수준의 연결 확인.
fn request_with(level: Option<Level>) -> AdapterRequest {
    AdapterRequest {
        provider: Provider::Claude,
        method: Method::Api,
        stage: None,
        level,
        connection: ConnectionValues {
            api_key: ApiKey::parse(API_KEY),
            ..ConnectionValues::default()
        },
        prompt: "질문".to_owned(),
    }
}

/// 이 답변 수준으로 연결 부품을 바로 부르고, 서버가 받은 본문을 돌려준다.
async fn body_with_level(level: Option<Level>) -> Value {
    let server = AiServer::start(Reply::new(200, SUCCESS)).await;
    let connections = calling(&server).connections;
    let line = connections.find(Provider::Claude, Method::Api).unwrap();
    let signals = line.adapter.as_ref().unwrap().call(request_with(level));
    let going_on = signals.take_while(|signal| ready(!matches!(signal, Signal::Done)));
    going_on.count().await;
    only_request(&server).body
}

#[tokio::test]
async fn no_level_means_the_default_level() {
    let without = body_with_level(None).await;
    assert_eq!(without, body_with_level(Some(Level::Default)).await);
}

#[tokio::test]
#[should_panic(expected = "실제 AI 회사를 부르려 했다")]
async fn a_test_that_would_call_the_real_company_fails() {
    let asking = Asking::with(with_secret_key(b'a')).await;
    asking.ask(Stage::Prd, "질문").await;
}

#[test]
fn a_test_server_must_be_on_this_computer() {
    assert!(ApiAccess::test_server("http://127.0.0.1:8080").is_some());
    for elsewhere in [
        "https://api.anthropic.com",
        "http://127.0.0.1.example.com:80",
        "http://127.0.0.1:80@example.com",
        "http://127.0.0.1",
        "",
    ] {
        assert!(ApiAccess::test_server(elsewhere).is_none(), "{elsewhere}");
    }
}

/// 조각 하나.
pub const PIECE: &str = r#"data: {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "하나"}}

"#;

#[tokio::test]
async fn letters_and_lines_may_arrive_in_pieces() {
    let bytes = SUCCESS.replace('\n', "\r\n").into_bytes();
    let parts = bytes.chunks(7).map(<[u8]>::to_vec).collect();
    let server = AiServer::start(Reply {
        parts,
        ..Reply::new(200, "")
    })
    .await;
    let expected = [chunks(&["Hello", " 세상"]), vec![AnswerPart::Done]].concat();
    assert_eq!(ask(&server).await, expected);
}

#[tokio::test]
async fn does_not_take_the_key_to_another_address() {
    let elsewhere = AiServer::start(Reply::new(200, SUCCESS)).await;
    let location = Some(format!("{}/v1/messages", elsewhere.url));
    let server = AiServer::start(Reply {
        location,
        ..Reply::new(307, "")
    })
    .await;

    let answer = ask(&server).await;

    assert_eq!(
        answer,
        [AnswerPart::Failed(FailureDetail::ProviderError.into())]
    );
    assert!(elsewhere.requests().is_empty());
}

/// 조각 하나를 보내고 끝내지 않는 답.
fn holding_piece() -> Reply {
    Reply {
        hold: true,
        ..Reply::new(200, PIECE)
    }
}

#[tokio::test]
async fn hangs_up_when_the_reader_stops() {
    let server = AiServer::start(holding_piece()).await;
    let asking = Asking::with(calling(&server)).await;
    let mut answer = asking.start(Stage::Prd, "질문").await;
    assert_eq!(answer.next().await, Some(chunk("하나")));

    drop(answer);

    server.wait_for_hang_up().await;
}

/// 한도 시간만 짧게 바꾼 연결 부품.
struct Impatient(Arc<dyn Adapter>);

impl Adapter for Impatient {
    fn limits(&self) -> SignalLimits {
        SignalLimits {
            first: Duration::from_secs(2),
            between: Duration::from_millis(100),
        }
    }

    fn call(&self, request: AdapterRequest) -> Signals {
        self.0.call(request)
    }
}

/// 이 설정의 모든 연결 부품을 짧게만 기다리게 한다.
fn impatient(options: AiOptions) -> AiOptions {
    let line = options.connections.find(Provider::Claude, Method::Api);
    let adapter = line.unwrap().adapter.clone().unwrap();
    let impatient: Arc<dyn Adapter> = Arc::new(Impatient(adapter));
    AiOptions {
        connections: options.connections.with_adapter(&impatient),
        ..options
    }
}

#[tokio::test]
async fn hangs_up_when_time_is_up() {
    let server = AiServer::start(holding_piece()).await;
    let asking = Asking::with(impatient(calling(&server))).await;

    let answer = asking.ask(Stage::Prd, "질문").await;

    assert_eq!(answer, piece_then(FailureDetail::Timeout));
    server.wait_for_hang_up().await;
}

#[test]
fn waits_as_long_as_the_research_says() {
    let connections = ConnectionList::default();
    let line = connections.find(Provider::Claude, Method::Api).unwrap();
    let limits = line.adapter.as_ref().unwrap().limits();
    let three_minutes = Duration::from_secs(180);
    assert_eq!(
        (limits.first, limits.between),
        (three_minutes, three_minutes)
    );
}
