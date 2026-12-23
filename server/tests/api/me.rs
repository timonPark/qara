use reqwest::Response;
use reqwest::header::COOKIE;
use serde_json::{Value, json};

use crate::client::{PASSWORD, assert_refused, cookie_header, log_in, new_email, sign_up};
use crate::server::{migrated_pool, start, unreachable_pool};

/// 쿠키를 실어 `GET /auth/me` 를 부른다.
async fn get_me(base: &str, cookie: &str) -> Response {
    let request = reqwest::Client::new().get(format!("{base}/auth/me"));
    request.header(COOKIE, cookie).send().await.unwrap()
}

/// 가입하고 로그인해 쿠키의 `이름=값` 만 돌려준다.
async fn cookie_of_new_account(base: &str, email: &str) -> String {
    sign_up(base, email, PASSWORD).await;
    let header = cookie_header(&log_in(base, email, PASSWORD).await);
    header.split(';').next().unwrap().to_owned()
}

#[tokio::test]
async fn returns_the_email_of_the_logged_in_account() {
    let base = start(migrated_pool().await).await;
    let email = new_email();
    let cookie = cookie_of_new_account(&base, &email).await;

    let response = get_me(&base, &format!("theme=dark; {cookie}")).await;

    assert_eq!(response.status(), 200);
    let body: Value = response.json().await.unwrap();
    assert_eq!(body, json!({ "email": email }));
}

#[tokio::test]
async fn refuses_an_expired_session() {
    let pool = migrated_pool().await;
    let base = start(pool.clone()).await;
    let email = new_email();
    let cookie = cookie_of_new_account(&base, &email).await;
    let expire = "UPDATE sessions SET expires_at = now()
                  WHERE account_id = (SELECT id FROM accounts WHERE email = $1)";
    let expired = sqlx::query(expire).bind(&email).execute(&pool).await;
    assert_eq!(expired.unwrap().rows_affected(), 1);

    let response = get_me(&base, &cookie).await;

    assert_refused(response, 401, "not_logged_in").await;
}

#[tokio::test]
async fn refuses_a_missing_or_unknown_token() {
    let base = start(migrated_pool().await).await;
    for cookie in ["", "theme=dark", "qara_session=", "qara_session=unknown"] {
        assert_refused(get_me(&base, cookie).await, 401, "not_logged_in").await;
    }
}

#[tokio::test]
async fn does_not_say_logged_out_when_the_db_is_unreachable() {
    let base = start(unreachable_pool()).await;

    let response = get_me(&base, "qara_session=any").await;

    assert_refused(response, 503, "db_unavailable").await;
}
