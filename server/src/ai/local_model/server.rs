use std::time::Duration;

use reqwest::redirect::Policy;
use reqwest::{Client, Response};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::json;

use super::super::failure::{Failure, FailureDetail};
use super::chat_request::ChatRequest;
use super::refusal::failure_in;
use super::shown_model::ShownModel;
use super::version::ServerVersion;

/// 서버에 닿기를 기다리는 시간. 꺼진 컴퓨터의 주소면 첫 신호의 한도를 다 기다리지 않게 한다.
const CONNECT_LIMIT: Duration = Duration::from_secs(10);

/// 저장된 주소로만 요청을 보내는 것. 서버가 알려 준 다른 주소로 따라가지 않고, 환경에 정해 둔 프록시도 쓰지 않는다.
pub fn direct_client() -> Client {
    let client = Client::builder()
        .redirect(Policy::none())
        .no_proxy()
        .connect_timeout(CONNECT_LIMIT);
    client.build().expect("고정된 설정이라 실패하지 않는다")
}

/// 로컬 모델이 도는 서버.
pub struct ModelServer {
    client: Client,
    base: String,
}

impl ModelServer {
    /// 이 주소의 서버. 주소 끝에 `/` 가 있든 없든 같은 경로로 보낸다.
    pub fn new(client: Client, base_url: &str) -> Self {
        Self {
            client,
            base: base_url.trim_end_matches('/').to_owned(),
        }
    }

    /// 서버의 버전을 묻는다.
    pub async fn version(&self) -> Result<ServerVersion, Failure> {
        let request = self.client.get(self.url("/api/version"));
        read_json(accepted(request.send().await).await?).await
    }

    /// 모델의 정보를 묻는다. 모델 이름만 보낸다.
    pub async fn show(&self, model: &str) -> Result<ShownModel, Failure> {
        read_json(self.post("/api/show", &json!({ "model": model })).await?).await
    }

    /// 글을 보내고 답의 흐름을 받는다.
    pub async fn chat(&self, request: &ChatRequest<'_>) -> Result<Response, Failure> {
        self.post("/api/chat", request).await
    }

    /// 이 경로로 보낸다.
    async fn post(&self, path: &str, body: &impl Serialize) -> Result<Response, Failure> {
        let request = self.client.post(self.url(path)).json(body);
        accepted(request.send().await).await
    }

    /// 이 서버에서 이 경로의 주소.
    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }
}

/// 성공한 응답만 남긴다. 실패면 까닭을 가려낸다.
async fn accepted(sent: reqwest::Result<Response>) -> Result<Response, Failure> {
    let response = sent.map_err(|error| failure_to_send(&error))?;
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    let text = response.text().await.unwrap_or_default();
    Err(failure_in(status, &text).into())
}

/// 응답의 본문을 읽는다. 약속한 모양이 아니면 다른 서버의 답이다.
async fn read_json<Content: DeserializeOwned>(response: Response) -> Result<Content, Failure> {
    let content = response.json().await;
    content.map_err(|_| FailureDetail::ProviderError.into())
}

/// 응답의 머리말도 받지 못한 실패.
fn failure_to_send(error: &reqwest::Error) -> Failure {
    if error.is_connect() {
        FailureDetail::Unreachable.into()
    } else {
        FailureDetail::ProviderError.into()
    }
}
