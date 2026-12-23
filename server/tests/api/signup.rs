use reqwest::header::SET_COOKIE;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::client::{PASSWORD, assert_refused, new_email, post, sign_up};
use crate::server::{migrated_pool, start, unreachable_pool};

#[tokio::test]
async fn returns_only_a_readable_recovery_code() {
    let base = start(migrated_pool().await).await;

    let response = sign_up(&base, &new_email(), PASSWORD).await;

    assert_eq!(response.status(), 201);
    assert!(response.headers().get(SET_COOKIE).is_none());
    let body: Value = response.json().await.unwrap();
    assert_eq!(body.as_object().unwrap().len(), 1);
    assert_readable(body["recovery_code"].as_str().unwrap());
}

/// 4자씩 `-` 로 나눈 12자이고, 헷갈리는 글자가 없다.
fn assert_readable(code: &str) {
    let groups: Vec<&str> = code.split('-').collect();
    assert!(groups.len() == 3 && groups.iter().all(|group| group.len() == 4));
    let readable = |letter: char| {
        (letter.is_ascii_uppercase() || letter.is_ascii_digit()) && !"0O1IL".contains(letter)
    };
    assert!(groups.concat().chars().all(readable), "{code}");
}

#[tokio::test]
async fn stores_only_hashes() {
    let pool = migrated_pool().await;
    let base = start(pool.clone()).await;
    let email = new_email();

    let response = sign_up(&base, &email, PASSWORD).await;

    let body: Value = response.json().await.unwrap();
    let code = body["recovery_code"].as_str().unwrap();
    let stored = StoredAccount::find(&pool, &email).await;
    assert!(stored.password_hash.starts_with("$argon2id$"));
    assert!(stored.recovery_code_hash.starts_with("$argon2id$"));
    for secret in [PASSWORD, code, &code.replace('-', "")] {
        assert!(!stored.whole_row.contains(secret));
    }
}

/// DB 에 남은 계정 한 줄.
#[derive(sqlx::FromRow)]
struct StoredAccount {
    password_hash: String,
    recovery_code_hash: String,
    whole_row: String,
}

impl StoredAccount {
    /// 이메일로 찾는다. 없으면 테스트가 실패한다.
    async fn find(pool: &PgPool, email: &str) -> Self {
        let query = "SELECT *, accounts::text AS whole_row FROM accounts WHERE email = $1";
        let found = sqlx::query_as(query).bind(email).fetch_one(pool).await;
        found.unwrap()
    }
}

#[tokio::test]
async fn simultaneous_signups_create_one_account() {
    let pool = migrated_pool().await;
    let base = start(pool.clone()).await;
    let email = new_email();

    let (first, second) = tokio::join!(
        sign_up(&base, &email, PASSWORD),
        sign_up(&base, &email, PASSWORD),
    );

    let (created, refused) = if first.status() == 201 {
        (first, second)
    } else {
        (second, first)
    };
    assert_eq!(created.status(), 201);
    assert_refused(refused, 409, "email_taken").await;
}

#[tokio::test]
async fn treats_case_and_outer_spaces_as_the_same_email() {
    let pool = migrated_pool().await;
    let base = start(pool.clone()).await;
    let email = new_email();
    let typed = format!(" {} ", email.to_uppercase());

    let first = sign_up(&base, &typed, PASSWORD).await;
    let second = sign_up(&base, &email, PASSWORD).await;

    assert_eq!(first.status(), 201);
    assert_refused(second, 409, "email_taken").await;
    StoredAccount::find(&pool, &email).await;
}

const MALFORMED_EMAILS: [&str; 10] = [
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
];

#[tokio::test]
async fn refuses_a_malformed_email() {
    let base = start(migrated_pool().await).await;
    let too_long = format!("{}@example.com", "a".repeat(250));
    for email in MALFORMED_EMAILS.into_iter().chain([too_long.as_str()]) {
        let response = sign_up(&base, email, PASSWORD).await;
        assert_refused(response, 422, "invalid_email").await;
    }
}

#[tokio::test]
async fn requires_eight_characters_not_bytes() {
    let base = start(migrated_pool().await).await;
    let email = new_email();

    // 한글 7자는 21바이트다.
    let short = sign_up(&base, &email, "일이삼사오육칠").await;
    let enough = sign_up(&base, &email, "일이삼사오육칠팔").await;

    assert_refused(short, 422, "password_too_short").await;
    assert_eq!(enough.status(), 201);
}

#[tokio::test]
async fn does_not_echo_a_malformed_body() {
    let base = start(migrated_pool().await).await;
    let body = json!({ "email": new_email(), "password": 1234567890 });

    let response = post(&format!("{base}/auth/signup"), body).await;

    assert_refused(response, 422, "invalid_request").await;
}

#[tokio::test]
async fn says_so_when_the_db_is_unreachable() {
    let base = start(unreachable_pool()).await;

    let response = sign_up(&base, &new_email(), PASSWORD).await;

    assert_refused(response, 503, "db_unavailable").await;
}
