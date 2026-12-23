mod common;

use common::{start_server, test_pool, unreachable_pool};
use reqwest::Response;
use reqwest::header::{COOKIE, SET_COOKIE};
use serde_json::{Value, json};
use sqlx::PgPool;

const PASSWORD: &str = "correct horse 비밀";

fn new_email() -> String {
    format!("user-{:016x}@example.com", rand::random::<u64>())
}

async fn post(base: &str, path: &str, body: Value) -> Response {
    reqwest::Client::new()
        .post(format!("{base}{path}"))
        .json(&body)
        .send()
        .await
        .unwrap()
}

async fn sign_up(base: &str, email: &str) -> String {
    let response = post(
        base,
        "/auth/signup",
        json!({ "email": email, "password": PASSWORD }),
    )
    .await;
    assert_eq!(response.status(), 201);
    let body: Value = response.json().await.unwrap();
    body["recovery_code"].as_str().unwrap().to_owned()
}

async fn assert_error(response: Response, status: u16, code: &str) {
    assert_eq!(response.status(), status);
    let body: Value = response.json().await.unwrap();
    assert_eq!(body, json!({ "error": code }));
}

/// 로그인하고 쿠키의 `이름=값` 을 돌려준다.
async fn log_in(base: &str, email: &str) -> String {
    let response = post(
        base,
        "/auth/login",
        json!({ "email": email, "password": PASSWORD }),
    )
    .await;
    assert_eq!(response.status(), 204);
    let cookie = response.headers()[SET_COOKIE].to_str().unwrap();
    cookie.split(';').next().unwrap().to_owned()
}

async fn me(base: &str, cookie: &str) -> Response {
    reqwest::Client::new()
        .get(format!("{base}/auth/me"))
        .header(COOKIE, cookie)
        .send()
        .await
        .unwrap()
}

async fn count_accounts(pool: &PgPool, email: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM accounts WHERE lower(email) = $1")
        .bind(email)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn signup_stores_only_hashes_and_returns_the_recovery_code_without_a_cookie() {
    let pool = test_pool().await;
    let base = start_server(pool.clone()).await;
    let email = new_email();

    let response = post(
        &base,
        "/auth/signup",
        json!({ "email": email, "password": PASSWORD }),
    )
    .await;

    assert_eq!(response.status(), 201);
    assert!(response.headers().get(SET_COOKIE).is_none());
    let body: Value = response.json().await.unwrap();
    assert_eq!(body.as_object().unwrap().len(), 1);
    let code = body["recovery_code"].as_str().unwrap();

    let (password_hash, recovery_code_hash, row): (String, String, String) = sqlx::query_as(
        "SELECT password_hash, recovery_code_hash, accounts::text FROM accounts WHERE email = $1",
    )
    .bind(&email)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(password_hash.starts_with("$argon2id$"));
    assert!(recovery_code_hash.starts_with("$argon2id$"));
    assert!(!row.contains(PASSWORD));
    assert!(!row.contains(code) && !row.contains(&code.replace('-', "")));
}

#[tokio::test]
async fn signup_treats_case_and_outer_spaces_as_the_same_email() {
    let pool = test_pool().await;
    let base = start_server(pool.clone()).await;
    let email = new_email();
    sign_up(&base, &format!(" {} ", email.to_uppercase())).await;

    let again = post(
        &base,
        "/auth/signup",
        json!({ "email": email, "password": PASSWORD }),
    )
    .await;

    assert_error(again, 409, "email_taken").await;
    assert_eq!(count_accounts(&pool, &email).await, 1);
    let stored: String = sqlx::query_scalar("SELECT email FROM accounts WHERE email = $1")
        .bind(&email)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(stored, email);
}

#[tokio::test]
async fn simultaneous_signups_create_one_account() {
    let pool = test_pool().await;
    let base = start_server(pool.clone()).await;
    let email = new_email();
    let body = json!({ "email": email, "password": PASSWORD });

    let (first, second) = tokio::join!(
        post(&base, "/auth/signup", body.clone()),
        post(&base, "/auth/signup", body.clone()),
    );

    let mut statuses = [first.status().as_u16(), second.status().as_u16()];
    statuses.sort();
    assert_eq!(statuses, [201, 409]);
    assert_eq!(count_accounts(&pool, &email).await, 1);
}

#[tokio::test]
async fn signup_rejects_a_malformed_email() {
    let base = start_server(test_pool().await).await;
    let too_long = format!("{}@example.com", "a".repeat(250));
    for email in [
        "",
        "name",
        "name@",
        "@example.com",
        "name@example",
        "name@example.",
        "name@.com",
        "na me@example.com",
        "a@b@example.com",
        "na\0me@example.com",
        &too_long,
    ] {
        let response = post(
            &base,
            "/auth/signup",
            json!({ "email": email, "password": PASSWORD }),
        )
        .await;
        assert_error(response, 422, "invalid_email").await;
    }
}

#[tokio::test]
async fn signup_requires_eight_characters_not_bytes() {
    let pool = test_pool().await;
    let base = start_server(pool.clone()).await;
    let email = new_email();

    // 한글 7자는 21바이트다.
    let short = post(
        &base,
        "/auth/signup",
        json!({ "email": email, "password": "일이삼사오육칠" }),
    )
    .await;
    assert_error(short, 422, "password_too_short").await;
    assert_eq!(count_accounts(&pool, &email).await, 0);

    let enough = post(
        &base,
        "/auth/signup",
        json!({ "email": email, "password": "일이삼사오육칠팔" }),
    )
    .await;
    assert_eq!(enough.status(), 201);
}

#[tokio::test]
async fn login_gives_a_cookie_that_identifies_the_account() {
    let pool = test_pool().await;
    let base = start_server(pool.clone()).await;
    let email = new_email();
    sign_up(&base, &email).await;

    let response = post(
        &base,
        "/auth/login",
        json!({ "email": format!(" {}", email.to_uppercase()), "password": PASSWORD }),
    )
    .await;

    assert_eq!(response.status(), 204);
    let header = response.headers()[SET_COOKIE].to_str().unwrap().to_owned();
    for attribute in ["HttpOnly", "SameSite=Lax", "Path=/", "Max-Age=2592000"] {
        assert!(header.contains(attribute), "{attribute} 가 없다: {header}");
    }
    let cookie = header.split(';').next().unwrap();
    let identified = me(&base, &format!("theme=dark; {cookie}")).await;
    assert_eq!(identified.status(), 200);
    assert_eq!(
        identified.json::<Value>().await.unwrap(),
        json!({ "email": email })
    );

    // DB 에는 토큰의 원문이 없고, 30일 뒤에 끝난다.
    let token = cookie.split_once('=').unwrap().1;
    let (token_hash, thirty_days): (String, bool) = sqlx::query_as(
        "SELECT token_hash, expires_at = sessions.created_at + interval '30 days'
         FROM sessions JOIN accounts ON accounts.id = account_id WHERE email = $1",
    )
    .bind(&email)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_ne!(token_hash, token);
    assert!(thirty_days);
}

#[tokio::test]
async fn login_answers_a_wrong_password_and_an_unknown_email_the_same_way() {
    let base = start_server(test_pool().await).await;
    let email = new_email();
    sign_up(&base, &email).await;

    for (email, password) in [(email, "wrong password"), (new_email(), PASSWORD)] {
        let response = post(
            &base,
            "/auth/login",
            json!({ "email": email, "password": password }),
        )
        .await;
        assert!(response.headers().get(SET_COOKIE).is_none());
        assert_error(response, 401, "invalid_credentials").await;
    }
}

#[tokio::test]
async fn me_rejects_requests_without_a_live_session() {
    let pool = test_pool().await;
    let base = start_server(pool.clone()).await;
    let email = new_email();
    sign_up(&base, &email).await;
    let cookie = log_in(&base, &email).await;
    sqlx::query(
        "UPDATE sessions SET expires_at = now()
         WHERE account_id = (SELECT id FROM accounts WHERE email = $1)",
    )
    .bind(&email)
    .execute(&pool)
    .await
    .unwrap();

    for cookie in ["", "qara_session=", "qara_session=unknown", &cookie] {
        assert_error(me(&base, cookie).await, 401, "not_logged_in").await;
    }
}

#[tokio::test]
async fn a_malformed_body_is_rejected_without_echoing_it() {
    let base = start_server(test_pool().await).await;

    let response = post(
        &base,
        "/auth/signup",
        json!({ "email": new_email(), "password": 1234567890 }),
    )
    .await;

    assert_error(response, 422, "invalid_request").await;
}

#[tokio::test]
async fn says_so_when_the_db_is_unreachable() {
    let base = start_server(unreachable_pool()).await;
    let body = json!({ "email": new_email(), "password": PASSWORD });

    let (signup, login, me) = tokio::join!(
        post(&base, "/auth/signup", body.clone()),
        post(&base, "/auth/login", body.clone()),
        me(&base, "qara_session=anything"),
    );
    for response in [signup, login, me] {
        assert_error(response, 503, "db_unavailable").await;
    }
}
