use reqwest::Response;
use reqwest::header::{COOKIE, SET_COOKIE};
use serde_json::{Value, json};
use sqlx::PgPool;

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

/// 가입하고, 그때 받은 쿠키의 `이름=값` 만 돌려준다.
pub async fn cookie_of_new_account(base: &str, email: &str) -> String {
    let header = cookie_header(&sign_up(base, email, PASSWORD).await);
    header.split(';').next().unwrap().to_owned()
}

/// 이 계정에 남은 로그인 상태의 수.
pub async fn count_sessions(pool: &PgPool, email: &str) -> i64 {
    let query = "SELECT count(*) FROM sessions JOIN accounts ON accounts.id = account_id
                 WHERE email = $1";
    let count = sqlx::query_scalar(query).bind(email).fetch_one(pool);
    count.await.unwrap()
}

/// 비밀번호를 초기화할 코드를 메일로 보내 달라고 한다.
pub async fn request_code(base: &str, email: &str) -> Response {
    post(
        &format!("{base}/auth/reset-code"),
        json!({ "email": email }),
    )
    .await
}

/// 메일로 받은 코드가 맞는지 묻는다.
pub async fn check_code(base: &str, email: &str, code: &str) -> Response {
    let body = json!({ "email": email, "code": code });
    post(&format!("{base}/auth/reset-code/check"), body).await
}

/// 메일로 받은 코드로 비밀번호를 바꾼다.
pub async fn reset(base: &str, email: &str, code: &str, new_password: &str) -> Response {
    let body = json!({ "email": email, "code": code, "new_password": new_password });
    post(&format!("{base}/auth/reset"), body).await
}
