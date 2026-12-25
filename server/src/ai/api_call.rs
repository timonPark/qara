//! API 연결 부품이 함께 쓰는 것. 요청 하나를 보내고, 조각으로 오는 응답을 신호로 바꾼다.
use futures_util::stream::{self, StreamExt};
use reqwest::redirect::Policy;
use reqwest::{Client, RequestBuilder, Response, StatusCode};

use super::adapter::{Signal, Signals};
use super::api_access::ApiAccess;
use super::api_key::ApiKey;
use super::event_lines::EventLines;
use super::failure::{Failure, FailureDetail};

/// 한 회사의 응답을 읽는 방법.
pub trait ApiReader: Send + Sync + 'static {
    /// 이벤트 하나의 뜻. 답의 조각도 끝도 아니면 `Signal::Alive` 다.
    fn read_event(&self, event: &str) -> Signal;

    /// 요청을 받아 주지 않은 응답의 뜻.
    fn read_refusal(&self, status: StatusCode, body: &str) -> Failure;
}

/// API 를 부르는 것. 복사본은 연결을 함께 쓴다.
#[derive(Clone)]
pub struct ApiClient {
    http: Client,
    access: ApiAccess,
}

impl ApiClient {
    /// 이 곳만 부른다. 리다이렉트는 따라가지 않는다. 키가 든 헤더가 다른 주소로 가기 때문이다.
    pub fn new(access: ApiAccess) -> Self {
        let http = Client::builder().redirect(Policy::none()).build();
        let http = http.expect("운영 체제의 TLS 를 쓸 수 있다");
        Self { http, access }
    }

    /// 회사의 주소에 보낼 요청. 헤더와 본문은 부르는 쪽이 더한다.
    pub fn post(&self, origin: &str, path: &str) -> RequestBuilder {
        self.http.post(self.access.url(origin, path))
    }
}

/// 요청을 보내고, 오는 것을 오는 대로 흘려보낸다. 이 흐름을 버리면 요청이 끊긴다.
/// `key` 는 로그에서 가린다.
pub fn call_api(request: RequestBuilder, key: ApiKey, reader: impl ApiReader) -> Signals {
    stream::once(open(request, key, reader)).flatten().boxed()
}

/// 요청을 보내고 응답의 머리말까지 받는다.
async fn open(request: RequestBuilder, key: ApiKey, reader: impl ApiReader) -> Signals {
    match request.send().await {
        Ok(response) if response.status().is_success() => read_events(Reading {
            response,
            lines: EventLines::default(),
            reader,
            key,
        }),
        Ok(response) => failed(refusal(response, &key, &reader).await),
        Err(error) if error.is_connect() => failed(FailureDetail::Unreachable.into()),
        Err(_) => failed(FailureDetail::ProviderError.into()),
    }
}

/// 이 실패 하나뿐인 흐름.
pub fn failed(failure: Failure) -> Signals {
    stream::iter([Signal::Failed(failure)]).boxed()
}

/// 요청을 받아 주지 않은 이유.
async fn refusal(response: Response, key: &ApiKey, reader: &impl ApiReader) -> Failure {
    let status = response.status();
    let body = response.text().await.unwrap_or_default();
    let failure = reader.read_refusal(status, &body);
    log_unexplained(failure, key, &format!("{status} {body}"));
    failure
}

/// 응답을 읽는 중.
struct Reading<Reader> {
    response: Response,
    lines: EventLines,
    reader: Reader,
    key: ApiKey,
}

impl<Reader: ApiReader> Reading<Reader> {
    /// 다음에 온 덩어리의 신호들. 끝을 알리는 이벤트 없이 끊기면 실패다.
    async fn next_signals(&mut self) -> Vec<Signal> {
        let Ok(Some(bytes)) = self.response.chunk().await else {
            return vec![Signal::Failed(FailureDetail::ProviderError.into())];
        };
        let events = self.lines.push(&bytes);
        let signals = events.iter().map(|event| self.read(event));
        // 이벤트가 끝나지 않은 덩어리도 AI 쪽이 살아 있다는 표시다.
        [Signal::Alive].into_iter().chain(signals).collect()
    }

    /// 이벤트 하나를 읽는다. 이유를 알 수 없는 실패면 로그에 남긴다.
    fn read(&self, event: &str) -> Signal {
        let signal = self.reader.read_event(event);
        if let Signal::Failed(failure) = signal {
            log_unexplained(failure, &self.key, event);
        }
        signal
    }
}

/// 응답이 끝날 때까지 읽는다. 끝이나 실패 뒤에는 받는 쪽이 흐름을 버린다.
fn read_events(reading: Reading<impl ApiReader>) -> Signals {
    let signals = stream::unfold(reading, async |mut reading| {
        Some((stream::iter(reading.next_signals().await), reading))
    });
    signals.flatten().boxed()
}

/// 로그에 남길 응답의 길이.
const MAX_LOGGED_LETTERS: usize = 500;

/// 화면의 안내로는 이유를 알 수 없는 실패만 로그에 남긴다. 키는 가린다.
fn log_unexplained(failure: Failure, key: &ApiKey, response: &str) {
    if failure == FailureDetail::ProviderError.into() {
        let masked = key.mask(response);
        let shown: String = masked.chars().take(MAX_LOGGED_LETTERS).collect();
        eprintln!("AI 쪽이 오류로 답했다: {shown}");
    }
}
