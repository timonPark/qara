use reqwest::Response;
use reqwest::header::{COOKIE, SET_COOKIE};
use serde_json::{Value, json};

pub const PASSWORD: &str = "correct horse 비밀";

/// 다른 테스트와 겹치지 않는 이메일.
pub fn new_email() -> String {
    format!("user-{:016x}@example.com", rand::random::<u64>())
}

/// 가입한다.
pub async fn sign_up(base: &str, email: &str, password: &str) -> Response {
    post(
        &format!("{base}/auth/signup"),
        json!({ "email": email, "password": password }),
    )
    .await
}

/// JSON 을 보낸다.
pub async fn post(url: &str, body: Value) -> Response {
    let request = reqwest::Client::new().post(url).json(&body);
    request.send().await.unwrap()
}

/// 거절의 상태 코드와 이유. 답에는 이유의 코드 말고 다른 것이 없어야 한다.
pub async fn assert_refused(response: Response, status: u16, reason: &str) {
    assert_eq!(response.status(), status);
    let body: Value = response.json().await.unwrap();
    assert_eq!(body, json!({ "error": reason }));
}

/// 로그인한다.
pub async fn log_in(base: &str, email: &str, password: &str) -> Response {
    let body = json!({ "email": email, "password": password });
    post(&format!("{base}/auth/login"), body).await
}

/// 답에 있는 쿠키 전체. 속성까지 들어 있다.
pub fn cookie_header(response: &Response) -> String {
    let header = &response.headers()[SET_COOKIE];
    header.to_str().unwrap().to_owned()
}

/// 쿠키를 실어 `GET /auth/me` 를 부른다.
pub async fn get_me(base: &str, cookie: &str) -> Response {
    let request = reqwest::Client::new().get(format!("{base}/auth/me"));
    request.header(COOKIE, cookie).send().await.unwrap()
}

/// 가입하고 로그인해 쿠키의 `이름=값` 만 돌려준다.
pub async fn cookie_of_new_account(base: &str, email: &str) -> String {
    sign_up(base, email, PASSWORD).await;
    let header = cookie_header(&log_in(base, email, PASSWORD).await);
    header.split(';').next().unwrap().to_owned()
}
