use std::convert::Infallible;
use std::net::Ipv4Addr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::http::header::LOCATION;
use axum::response::{IntoResponse, Response};
use futures_util::stream::{self, StreamExt};
use serde_json::{Value, json};
use tokio::net::TcpListener;

/// 받은 요청 하나.
#[derive(Clone, Debug)]
pub struct Received {
    pub path: String,
    /// 헤더의 이름과 값을 모두 이은 글.
    pub headers: String,
    pub body: Value,
}

/// 주소 하나에 할 답.
#[derive(Clone)]
pub struct Reply {
    pub status: u16,
    pub text: String,
    /// 있으면 이 주소로 가라고 한다.
    pub location: Option<String>,
    /// 글을 내보낸 뒤 끝내지 않고 붙들고 있는가.
    pub hold: bool,
}

/// 서버가 주소마다 할 답. 처음 값은 `docs/qara-ai-connection.md` 5.7 의 성공 본보기다.
#[derive(Clone)]
pub struct Replies {
    pub version: Reply,
    pub show: Reply,
    pub chat: Reply,
}

/// Ollama 의 규격으로 답하는 테스트용 로컬 서버.
pub struct Ollama {
    pub url: String,
    shared: Arc<Shared>,
}

/// 서버와 테스트가 함께 보는 것.
struct Shared {
    replies: Replies,
    received: Mutex<Vec<Received>>,
    hung_up: AtomicBool,
}

impl Reply {
    /// 이 상태 코드와 글로 답한다.
    pub fn new(status: u16, text: &str) -> Self {
        Self {
            status,
            text: text.to_owned(),
            location: None,
            hold: false,
        }
    }

    /// 다른 주소로 가라는 답.
    pub fn pointing(status: u16, location: &str) -> Self {
        Self {
            location: Some(location.to_owned()),
            ..Self::new(status, "")
        }
    }

    /// 성공한 답.
    pub fn json(value: &Value) -> Self {
        Self::new(200, &value.to_string())
    }

    /// 이 글을 내보내고 끝내지 않는다.
    pub fn holding(text: &str) -> Self {
        Self {
            hold: true,
            ..Self::new(200, text)
        }
    }
}

impl Default for Replies {
    /// 생각을 지원하지 않는 모델이 "Hello" 라고 답하고 끝난다.
    fn default() -> Self {
        Self {
            version: Reply::json(&json!({ "version": "0.40.25" })),
            show: Reply::json(&model_info(131_072, &["completion"])),
            chat: Reply::new(200, &[line("Hello"), end("stop")].concat()),
        }
    }
}

/// `/api/show` 의 답. 문맥의 최대와 할 수 있는 일.
pub fn model_info(max_context: u64, capabilities: &[&str]) -> Value {
    json!({
        "capabilities": capabilities,
        "model_info": { "general.architecture": "llama", "llama.context_length": max_context },
    })
}

/// 답의 조각이 든 줄.
pub fn line(content: &str) -> String {
    let message = json!({ "role": "assistant", "content": content });
    let created_at = "2025-10-17T23:14:07.414671Z";
    let line =
        json!({ "model": "gemma4", "created_at": created_at, "message": message, "done": false });
    format!("{line}\n")
}

/// 끝을 알리는 줄.
pub fn end(reason: &str) -> String {
    let message = json!({ "role": "assistant", "content": "" });
    let line =
        json!({ "model": "gemma4", "message": message, "done": true, "done_reason": reason });
    format!("{line}\n")
}

impl Ollama {
    /// 비어 있는 포트에 켠다.
    pub async fn start(replies: Replies) -> Self {
        let shared = Arc::new(Shared {
            replies,
            received: Mutex::default(),
            hung_up: AtomicBool::new(false),
        });
        let router = Router::new()
            .fallback(answer)
            .with_state(Arc::clone(&shared));
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
        Self { url, shared }
    }

    /// 지금까지 받은 요청들.
    pub fn received(&self) -> Vec<Received> {
        self.shared.received.lock().unwrap().clone()
    }

    /// 받은 요청의 주소들.
    pub fn paths(&self) -> Vec<String> {
        self.received().into_iter().map(|r| r.path).collect()
    }

    /// `/api/chat` 이 받은 본문.
    pub fn chat_body(&self) -> Value {
        let received = self.received();
        let chat = received.iter().find(|r| r.path == "/api/chat");
        chat.expect("글을 받지 않았다").body.clone()
    }

    /// 붙들고 있던 답을 부른 쪽이 끊었는가.
    pub fn hung_up(&self) -> bool {
        self.shared.hung_up.load(Ordering::SeqCst)
    }
}

/// 받은 것을 적고, 그 주소에 정해 둔 답을 한다.
async fn answer(State(shared): State<Arc<Shared>>, request: Request) -> Response {
    let (parts, body) = request.into_parts();
    let body = axum::body::to_bytes(body, usize::MAX).await.unwrap();
    let path = parts.uri.path().to_owned();
    let replies = &shared.replies;
    let reply = match path.as_str() {
        "/api/version" => replies.version.clone(),
        "/api/show" => replies.show.clone(),
        "/api/chat" => replies.chat.clone(),
        _ => Reply::new(404, "404 page not found"),
    };
    let received = Received {
        path,
        headers: format!("{:?}", parts.headers),
        body: serde_json::from_slice(&body).unwrap_or_default(),
    };
    shared.received.lock().unwrap().push(received);
    respond(&shared, reply)
}

/// 붙들고 있는 답이 버려지면 끊긴 것으로 적는다.
struct Held(Arc<Shared>);

impl Drop for Held {
    fn drop(&mut self) {
        self.0.hung_up.store(true, Ordering::SeqCst);
    }
}

/// 정해 둔 답을 내보낸다.
fn respond(shared: &Arc<Shared>, reply: Reply) -> Response {
    let status = StatusCode::from_u16(reply.status).unwrap();
    if let Some(location) = reply.location {
        return (status, [(LOCATION, location)]).into_response();
    }
    if !reply.hold {
        return (status, reply.text).into_response();
    }
    let held = Held(Arc::clone(shared));
    let text = stream::iter([Ok::<_, Infallible>(Bytes::from(reply.text))]);
    let never = stream::once(async move {
        let _held = held;
        std::future::pending().await
    });
    (status, Body::from_stream(text.chain(never))).into_response()
}
