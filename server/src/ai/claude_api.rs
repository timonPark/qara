//! Claude 를 API 키로 부르는 연결 부품. 규격의 근거는 `docs/qara-ai-connection.md` 2.1 에 있다.
use std::time::Duration;

use reqwest::StatusCode;
use serde::Deserialize;
use serde_json::{Value, json};

use super::adapter::{Adapter, AdapterRequest, Signal, SignalLimits, Signals};
use super::api_access::ApiAccess;
use super::api_call::{ApiClient, ApiReader, call_api, failed};
use super::failure::{Failure, FailureDetail, FailureKind};

const ORIGIN: &str = "https://api.anthropic.com";
const PATH: &str = "/v1/messages";
const VERSION: &str = "2026-10-21";

/// 모델 이름을 비워 두었을 때 쓰는 모델.
const DEFAULT_MODEL: &str = "claude-opus-5-6";
/// 기본 모델의 최대. 사용자가 적은 모델에도 같은 값을 보낸다.
const MAX_TOKENS: u32 = 128_000;
/// 답변 수준 "기본"의 값.
const EFFORT: &str = "medium";

/// Claude API 연결 부품.
pub struct ClaudeApi {
    client: ApiClient,
}

impl ClaudeApi {
    /// `access` 가 정한 곳을 부른다.
    pub fn new(access: ApiAccess) -> Self {
        let client = ApiClient::new(access);
        Self { client }
    }
}

impl Adapter for ClaudeApi {
    /// 생각하는 동안의 간격이 문서에 없어, Claude Code 가 같은 API 에 쓰는 값을 따른다.
    fn limits(&self) -> SignalLimits {
        SignalLimits {
            first: Duration::from_secs(180),
            between: Duration::from_secs(180),
        }
    }

    fn call(&self, request: AdapterRequest) -> Signals {
        let Some(key) = request.connection.api_key else {
            return failed(FailureDetail::NoApiKey.into());
        };
        let model = request.connection.model;
        let body = body(model.as_deref().unwrap_or(DEFAULT_MODEL), &request.prompt);
        let post = self.client.post(ORIGIN, PATH).json(&body);
        let post = post
            .header("anthropic-version", VERSION)
            .header("x-api-key", key.as_str());
        call_api(post, key, ClaudeReader)
    }
}

/// 요청의 본문. `thinking` 과 `temperature` 따위는 넣으면 거절된다.
fn body(model: &str, prompt: &str) -> Value {
    json!({
        "model": model,
        "max_tokens": MAX_TOKENS,
        "stream": true,
        "output_config": { "effort": EFFORT },
        "messages": [{ "role": "user", "content": prompt }],
    })
}

/// 스트림의 이벤트. 모르는 종류는 넘긴다.
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Event {
    ContentBlockDelta {
        delta: BlockDelta,
    },
    MessageDelta {
        delta: MessageDelta,
    },
    MessageStop,
    Error {
        error: ClaudeError,
    },
    #[serde(other)]
    Unknown,
}

/// 블록에 더해지는 것. 글만 답의 조각이다.
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum BlockDelta {
    TextDelta {
        text: String,
    },
    #[serde(other)]
    Unknown,
}

/// 답 전체에 대해 알려 주는 것.
#[derive(Deserialize)]
struct MessageDelta {
    /// 답을 멈춘 이유.
    stop_reason: Option<String>,
}

impl MessageDelta {
    /// 온전히 끝난 것이면 뒤이어 `message_stop` 이 온다. 그 밖의 이유로 멈췄으면 온전한 답이 아니다.
    fn signal(&self) -> Signal {
        match self.stop_reason.as_deref() {
            None | Some("end_turn") => Signal::Alive,
            Some("max_tokens" | "model_context_window_exceeded") => {
                Signal::Failed(FailureKind::Truncated.into())
            }
            Some(_) => Signal::Failed(FailureDetail::ProviderError.into()),
        }
    }
}

/// Claude 의 응답을 읽는다.
struct ClaudeReader;

impl ApiReader for ClaudeReader {
    fn read_event(&self, event: &str) -> Signal {
        match serde_json::from_str(event) {
            Ok(Event::ContentBlockDelta {
                delta: BlockDelta::TextDelta { text },
            }) => Signal::Chunk(text),
            Ok(Event::MessageDelta { delta }) => delta.signal(),
            Ok(Event::Error { error }) => Signal::Failed(error.failure()),
            Ok(Event::MessageStop) => Signal::Done,
            _ => Signal::Alive,
        }
    }

    fn read_refusal(&self, status: StatusCode, body: &str) -> Failure {
        let refusal = serde_json::from_str(body);
        let error = refusal.map_or_else(|_| ClaudeError::from(status), |Refusal { error }| error);
        error.failure()
    }
}

/// 거절한 응답의 본문.
#[derive(Deserialize)]
struct Refusal {
    error: ClaudeError,
}

/// 오류의 종류와 글. 응답의 본문과 스트림 도중의 이벤트에서 모양이 같다.
#[derive(Deserialize)]
struct ClaudeError {
    #[serde(rename = "type")]
    kind: String,
    message: String,
}

/// 중간의 다른 서버가 막아 본문을 읽지 못할 때 상태 코드로 아는 것. 404 는 모델 때문인지 알 수 없다.
impl From<StatusCode> for ClaudeError {
    fn from(status: StatusCode) -> Self {
        let kind = match status {
            StatusCode::UNAUTHORIZED => "authentication_error",
            StatusCode::PAYMENT_REQUIRED => "billing_error",
            StatusCode::PAYLOAD_TOO_LARGE => "request_too_large",
            StatusCode::TOO_MANY_REQUESTS => "rate_limit_error",
            _ => "",
        };
        Self {
            kind: kind.to_owned(),
            message: String::new(),
        }
    }
}

impl ClaudeError {
    /// 근거는 `docs/qara-ai-connection.md` 6.2 의 표다.
    fn failure(&self) -> Failure {
        match self.kind.as_str() {
            "authentication_error" => FailureDetail::ApiKeyRejected.into(),
            // 주소는 고정이라 없는 것은 모델뿐이다.
            "not_found_error" => FailureDetail::UnknownModel.into(),
            "rate_limit_error" | "billing_error" => FailureKind::RateLimited.into(),
            "request_too_large" => FailureDetail::InputTooLong.into(),
            "invalid_request_error" => self.bad_request(),
            _ => FailureDetail::ProviderError.into(),
        }
    }

    /// 400 은 종류가 모두 같아 글로 가를 수밖에 없다. 글은 바뀔 수 있으므로 맞는 것이 없으면 그 밖의 오류다.
    fn bad_request(&self) -> Failure {
        let says = |words: &str| self.message.contains(words);
        if self.message.starts_with("You have reached your specified") {
            FailureKind::RateLimited.into()
        } else if says("prompt is too long") {
            FailureDetail::InputTooLong.into()
        } else if ["max_tokens", "effort", "thinking"].into_iter().any(says) {
            FailureDetail::ModelRejectsSettings.into()
        } else {
            FailureDetail::ProviderError.into()
        }
    }
}
