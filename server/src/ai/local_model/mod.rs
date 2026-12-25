//! 로컬 모델의 연결 부품. Ollama 의 `/api/chat` 규격으로 부른다. 근거는 `docs/qara-ai-connection.md` 3절에 있다.
mod answer_lines;
mod chat_request;
mod cloud;
mod refusal;
mod server;
mod shown_model;
mod version;

use std::time::Duration;

use futures_util::stream::{self, StreamExt};
use reqwest::Client;

use super::adapter::{Adapter, AdapterRequest, Signal, SignalLimits, Signals};
use super::failure::{Failure, FailureDetail};
use answer_lines::read_answer;
use chat_request::ChatRequest;
use cloud::is_cloud_name;
use server::{ModelServer, direct_client};

/// 저장된 주소의 서버에서 도는 모델을 부른다.
pub struct LocalModel {
    client: Client,
    limits: SignalLimits,
}

/// 모델을 메모리에 올리고 글을 다 읽을 때까지 서버가 아무것도 보내지 않아 첫 신호를 오래 기다린다.
/// 근거는 `docs/qara-ai-connection.md` 3절의 "한도 시간"에 있다.
const LIMITS: SignalLimits = SignalLimits {
    first: Duration::from_secs(600),
    between: Duration::from_secs(120),
};

impl Default for LocalModel {
    fn default() -> Self {
        Self::with_limits(LIMITS)
    }
}

impl LocalModel {
    /// 한도 시간이 이것인 연결 부품.
    pub fn with_limits(limits: SignalLimits) -> Self {
        let client = direct_client();
        Self { client, limits }
    }
}

impl Adapter for LocalModel {
    fn limits(&self) -> SignalLimits {
        self.limits
    }

    fn call(&self, request: AdapterRequest) -> Signals {
        let client = self.client.clone();
        let answer = async {
            let started = start(client, request).await;
            started.unwrap_or_else(|failure| stream::iter([Signal::Failed(failure)]).boxed())
        };
        stream::once(answer).flatten().boxed()
    }
}

/// 글을 보내고 답을 받기 시작한다.
async fn start(client: Client, request: AdapterRequest) -> Result<Signals, Failure> {
    let connection = request.connection;
    let server = ModelServer::new(client, &connection.base_url.unwrap_or_default());
    let model = connection.model.unwrap_or_default();
    if is_cloud_name(&model) {
        return Err(FailureDetail::CloudModel.into());
    }
    if !server.version().await?.is_new_enough() {
        return Err(FailureDetail::ProviderError.into());
    }
    let shown = server.show(&model).await?;
    if shown.runs_elsewhere() {
        return Err(FailureDetail::CloudModel.into());
    }
    let chat = ChatRequest::new(&model, &request.prompt, &shown);
    let response = server.chat(&chat).await?;
    Ok(read_answer(response))
}
