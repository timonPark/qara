use std::convert::Infallible;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::State;
use axum::http::{HeaderMap, Uri};
use axum::response::Response;
use futures_util::stream::{self, StreamExt};
use serde_json::Value;
use tokio::time::{sleep, timeout};

use crate::server::serve;

/// AI 회사 대신 답하는 테스트용 로컬 서버. API 연결 부품이 실제 주소 대신 이 서버를 부르게 한다.
pub struct AiServer {
    pub url: String,
    shared: Arc<Shared>,
}

/// 답하는 쪽과 테스트가 함께 보는 것.
struct Shared {
    reply: Reply,
    requests: Mutex<Vec<Received>>,
    hang_ups: AtomicUsize,
}

/// 테스트용 서버가 할 답.
#[derive(Clone)]
pub struct Reply {
    pub status: u16,
    /// 한 덩어리씩 따로 보낼 본문.
    pub parts: Vec<Vec<u8>>,
    /// 본문을 보낸 뒤 끝내지 않고 연결을 열어 둔다.
    pub hold: bool,
    /// 있으면 이 주소로 가라고 한다.
    pub location: Option<String>,
}

/// 테스트용 서버가 받은 요청.
#[derive(Clone)]
pub struct Received {
    pub path: String,
    pub headers: HeaderMap,
    pub body: Value,
}

/// 답이 끝나기 전에 부른 쪽이 연결을 끊으면 센다.
struct HangUp(Arc<Shared>);

impl Drop for HangUp {
    fn drop(&mut self) {
        self.0.hang_ups.fetch_add(1, Ordering::SeqCst);
    }
}

impl Reply {
    /// 이 상태 코드와 본문으로 끝나는 답.
    pub fn new(status: u16, body: &str) -> Self {
        Self {
            status,
            parts: vec![body.as_bytes().to_owned()],
            hold: false,
            location: None,
        }
    }
}

impl AiServer {
    /// 모든 요청에 이 답을 하는 서버를 띄운다.
    pub async fn start(reply: Reply) -> Self {
        let shared = Arc::new(Shared {
            reply,
            requests: Mutex::default(),
            hang_ups: AtomicUsize::default(),
        });
        let router = Router::new().fallback(answer);
        let url = serve(router.with_state(Arc::clone(&shared))).await;
        Self { url, shared }
    }

    /// 지금까지 받은 요청들.
    pub fn requests(&self) -> Vec<Received> {
        self.shared.requests.lock().unwrap().clone()
    }

    /// 부른 쪽이 연결을 끊을 때까지 기다린다. 끊지 않으면 실패한다.
    pub async fn wait_for_hang_up(&self) {
        let hung_up = async {
            while self.shared.hang_ups.load(Ordering::SeqCst) == 0 {
                sleep(Duration::from_millis(10)).await;
            }
        };
        timeout(Duration::from_secs(5), hung_up).await.unwrap();
    }
}

/// 요청을 적어 두고 정해 준 답을 한다.
async fn answer(
    State(shared): State<Arc<Shared>>,
    uri: Uri,
    headers: HeaderMap,
    body: String,
) -> Response {
    let received = Received {
        path: uri.path().to_owned(),
        headers,
        body: serde_json::from_str(&body).unwrap_or_default(),
    };
    shared.requests.lock().unwrap().push(received);
    let response = Response::builder().status(shared.reply.status);
    let response = match &shared.reply.location {
        Some(location) => response.header("location", location),
        None => response,
    };
    response.body(body_of(&shared)).unwrap()
}

/// 답의 본문. 덩어리 사이를 조금 띄워 따로 닿게 한다.
fn body_of(shared: &Arc<Shared>) -> Body {
    let parts = stream::iter(shared.reply.parts.clone()).then(async |part| {
        sleep(Duration::from_millis(10)).await;
        Ok::<_, Infallible>(part)
    });
    if !shared.reply.hold {
        return Body::from_stream(parts);
    }
    let hang_up = HangUp(Arc::clone(shared));
    let held = stream::once(async move {
        let _hang_up = hang_up;
        std::future::pending().await
    });
    Body::from_stream(parts.chain(held))
}
