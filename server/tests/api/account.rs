use reqwest::header::COOKIE;
use reqwest::{Method, Response};
use serde_json::Value;

use crate::client::{cookie_of_new_account, new_email};

/// 새로 가입해 로그인한 계정 하나.
pub struct Account {
    base: String,
    pub email: String,
    cookie: String,
}

impl Account {
    /// 이 서버에 가입한다.
    pub async fn new(base: &str) -> Self {
        let email = new_email();
        let cookie = cookie_of_new_account(base, &email).await;
        let base = base.to_owned();
        Self {
            base,
            email,
            cookie,
        }
    }

    /// 로그인하지 않은 사람.
    pub fn logged_out(base: &str) -> Self {
        Self {
            base: base.to_owned(),
            email: String::new(),
            cookie: String::new(),
        }
    }

    /// 로그인한 채로 부른다. 본문이 `null` 이면 본문 없이 보낸다.
    pub async fn send(&self, method: Method, path: &str, body: Value) -> Response {
        let url = format!("{}{path}", self.base);
        let request = reqwest::Client::new().request(method, url);
        let request = request.header(COOKIE, &self.cookie);
        let request = if body.is_null() {
            request
        } else {
            request.json(&body)
        };
        request.send().await.unwrap()
    }

    /// Claude 의 연결을 저장한다.
    pub async fn save_claude(&self, connection: Value) -> Response {
        self.send(Method::PUT, "/ai/connections/claude", connection)
            .await
    }

    /// 로컬 모델의 연결을 저장한다.
    pub async fn save_local(&self, connection: Value) -> Response {
        self.send(Method::PUT, "/ai/connections/local", connection)
            .await
    }

    /// Claude 에 저장한 API 키를 지운다.
    pub async fn delete_claude_key(&self) -> Response {
        let path = "/ai/connections/claude/api-key";
        self.send(Method::DELETE, path, Value::Null).await
    }

    /// `GET /ai/settings` 의 답.
    pub async fn ai_settings(&self) -> Value {
        let response = self.send(Method::GET, "/ai/settings", Value::Null).await;
        assert_eq!(response.status(), 200);
        response.json().await.unwrap()
    }
}
