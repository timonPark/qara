use std::time::Duration;

use futures_util::stream::BoxStream;

use super::api_key::ApiKey;
use super::failure::Failure;
use super::kinds::{Level, Method, Provider, Stage};

/// 연결 부품. 한 AI 를 한 연결 방식으로 실제로 부른다.
pub trait Adapter: Send + Sync {
    /// 이 연결이 신호를 기다리는 한도 시간.
    fn limits(&self) -> SignalLimits {
        SignalLimits::default()
    }

    /// 부르고, AI 쪽에서 오는 것을 오는 대로 흘려보낸다. 끝이나 실패 하나로 끝난다.
    /// 받는 쪽이 이 흐름을 버리면 곧바로 멈춰야 한다. API 요청은 끊고 CLI 프로세스는 끝낸다.
    fn call(&self, request: AdapterRequest) -> Signals;
}

/// AI 쪽에서 오는 신호를 기다리는 한도 시간. 넘기면 그 호출은 `timeout` 으로 끝난다.
#[derive(Clone, Copy, Debug)]
pub struct SignalLimits {
    /// 부른 때부터 첫 신호까지.
    pub first: Duration,
    /// 신호와 그다음 신호 사이.
    pub between: Duration,
}

impl Default for SignalLimits {
    /// 근거는 `docs/qara-ai-connection.md` 4.4 에 있다.
    fn default() -> Self {
        Self {
            first: Duration::from_secs(120),
            between: Duration::from_secs(120),
        }
    }
}

/// 연결 부품이 흘려보내는 것들.
pub type Signals = BoxStream<'static, Signal>;

/// 연결 부품이 받는 것. API 키가 로그에 찍히지 않도록 Debug 를 붙이지 않는다.
pub struct AdapterRequest {
    pub provider: Provider,
    pub method: Method,
    /// 가짜 AI 가 대본을 고르고 기록하는 데 쓴다. 연결 확인은 단계에 속하지 않아 비어 있다.
    pub stage: Option<Stage>,
    /// 고르지 않는 요청이면 비어 있다. 연결 부품은 `level_to_send` 나 `effort` 를 쓴다.
    pub level: Option<Level>,
    pub connection: ConnectionValues,
    pub prompt: String,
}

impl AdapterRequest {
    /// AI 에 보낼 답변 수준. 수준이 없는 요청은 "기본"과 같다.
    pub fn level_to_send(&self) -> Level {
        self.level.unwrap_or(Level::Default)
    }

    /// 답변 수준을 세 회사의 모델이 모두 받는 이름으로 적은 것. 근거는 `docs/qara-ai-connection.md` 4.1 에 있다.
    pub fn effort(&self) -> &'static str {
        match self.level_to_send() {
            Level::Default => "medium",
            Level::Deep => "high",
        }
    }
}

/// 저장한 연결의 값 가운데 그 연결 방식이 쓰는 것. API 키의 원문이 있어 Debug 를 붙이지 않는다.
#[derive(Default)]
pub struct ConnectionValues {
    pub api_key: Option<ApiKey>,
    /// 없으면 그 연결의 기본 모델을 쓴다.
    pub model: Option<String>,
    pub base_url: Option<String>,
}

/// AI 쪽에서 온 것 하나.
pub enum Signal {
    /// 답의 조각은 아니지만 AI 가 살아 있다는 표시. 한도 시간을 다시 재게 한다.
    Alive,
    /// 답의 조각.
    Chunk(String),
    /// 답이 온전히 끝났다.
    Done,
    /// 실패로 끝났다. 조각을 내보낸 뒤에도 올 수 있다.
    Failed(Failure),
}
