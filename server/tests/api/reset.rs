use std::time::Duration;

use reqwest::header::SET_COOKIE;
use serde_json::Value;
use sqlx::PgPool;
use tokio::time::sleep;

use crate::client::{
    PASSWORD, assert_refused, cookie_header, count_sessions, get_me, log_in, new_email,
    recovery_code_in, recovery_code_of_new_account, reset,
};
use crate::server::{migrated_pool, start, unreachable_pool};

const NEW_PASSWORD: &str = "새 비밀번호 5678";

#[tokio::test]
async fn changes_the_password_and_returns_only_a_new_recovery_code() {
    let base = start(migrated_pool().await).await;
    let email = new_email();
    let code = recovery_code_of_new_account(&base, &email).await;

    let response = reset(&base, &email, &code, NEW_PASSWORD).await;

    assert_eq!(response.status(), 200);
    assert!(response.headers().get(SET_COOKIE).is_none());
    let body: Value = response.json().await.unwrap();
    assert_eq!(body.as_object().unwrap().len(), 1);
    assert_ne!(body["recovery_code"].as_str().unwrap(), code);
    let old = log_in(&base, &email, PASSWORD).await;
    assert_refused(old, 401, "invalid_credentials").await;
    assert_eq!(log_in(&base, &email, NEW_PASSWORD).await.status(), 204);
}

#[tokio::test]
async fn refuses_the_used_code_and_accepts_the_new_one() {
    let base = start(migrated_pool().await).await;
    let email = new_email();
    let used = recovery_code_of_new_account(&base, &email).await;
    let new = recovery_code_in(reset(&base, &email, &used, NEW_PASSWORD).await).await;

    let with_used = reset(&base, &email, &used, PASSWORD).await;
    let with_new = reset(&base, &email, &new, PASSWORD).await;

    assert_refused(with_used, 401, "invalid_credentials").await;
    assert_eq!(with_new.status(), 200);
}

#[tokio::test]
async fn logs_out_every_browser_of_only_that_account() {
    let pool = migrated_pool().await;
    let base = start(pool.clone()).await;
    let (email, other_email) = (new_email(), new_email());
    let code = recovery_code_of_new_account(&base, &email).await;
    recovery_code_of_new_account(&base, &other_email).await;
    let cookie = cookie_header(&log_in(&base, &email, PASSWORD).await);
    log_in(&base, &email, PASSWORD).await;
    log_in(&base, &other_email, PASSWORD).await;

    reset(&base, &email, &code, NEW_PASSWORD).await;

    assert_eq!(count_sessions(&pool, &email).await, 0);
    assert_eq!(count_sessions(&pool, &other_email).await, 1);
    assert_refused(get_me(&base, &cookie).await, 401, "not_logged_in").await;
}

#[tokio::test]
async fn accepts_the_code_however_it_is_typed() {
    let base = start(migrated_pool().await).await;
    let email = new_email();
    let code = recovery_code_of_new_account(&base, &email).await;

    let without_dashes = reset(&base, &email, &code.replace('-', ""), NEW_PASSWORD).await;
    let code = recovery_code_in(without_dashes).await;
    let typed = format!(" {} ", code.to_lowercase().replace('-', " "));
    let lowercase = reset(&base, &email, &typed, NEW_PASSWORD).await;
    // 메모 앱은 `-` 를 다른 줄표로 바꾸기도 한다.
    let typed = format!("{}.", recovery_code_in(lowercase).await.replace('-', "–"));
    let other_dashes = reset(&base, &email, &typed, NEW_PASSWORD).await;

    assert_eq!(other_dashes.status(), 200);
}

#[tokio::test]
async fn refuses_a_wrong_code_and_an_unknown_email_the_same_way() {
    let base = start(migrated_pool().await).await;
    let (email, unknown_email) = (new_email(), new_email());
    let code = recovery_code_of_new_account(&base, &email).await;

    for (email, code) in [
        (email.as_str(), "AAAA-AAAA-AAAA"),
        (email.as_str(), "short"),
        (unknown_email.as_str(), code.as_str()),
        ("no-at-sign", code.as_str()),
    ] {
        let response = reset(&base, email, code, NEW_PASSWORD).await;
        assert_refused(response, 401, "invalid_credentials").await;
    }
}

#[tokio::test]
async fn a_refused_code_changes_nothing() {
    let pool = migrated_pool().await;
    let base = start(pool.clone()).await;
    let email = new_email();
    let code = recovery_code_of_new_account(&base, &email).await;
    log_in(&base, &email, PASSWORD).await;

    reset(&base, &email, "AAAA-AAAA-AAAA", NEW_PASSWORD).await;

    assert_eq!(count_sessions(&pool, &email).await, 1);
    assert_eq!(log_in(&base, &email, PASSWORD).await.status(), 204);
    let with_code = reset(&base, &email, &code, NEW_PASSWORD).await;
    assert_eq!(with_code.status(), 200);
}

#[tokio::test]
async fn refuses_a_short_password_and_keeps_the_code() {
    let base = start(migrated_pool().await).await;
    let email = new_email();
    let code = recovery_code_of_new_account(&base, &email).await;

    let short = reset(&base, &email, &code, "1234567").await;

    assert_refused(short, 422, "password_too_short").await;
    assert_eq!(log_in(&base, &email, PASSWORD).await.status(), 204);
    assert_eq!(
        reset(&base, &email, &code, NEW_PASSWORD).await.status(),
        200
    );
}

/// 계정 줄을 잡아 두었다가 놓는다. 그사이에 들어온 요청들이 같은 줄을 두고 반드시 겹친다.
async fn hold_account(pool: &PgPool, email: &str) {
    let mut holding = pool.begin().await.unwrap();
    let lock = sqlx::query("SELECT id FROM accounts WHERE email = $1 FOR UPDATE").bind(email);
    lock.execute(&mut *holding).await.unwrap();
    sleep(Duration::from_millis(600)).await;
    holding.rollback().await.unwrap();
}

/// 앞의 일이 줄을 서도록 기다렸다가 한다.
async fn after_a_while<Outcome>(work: impl Future<Output = Outcome>) -> Outcome {
    sleep(Duration::from_millis(200)).await;
    work.await
}

#[tokio::test]
async fn one_code_resets_only_once_even_when_used_simultaneously() {
    let pool = migrated_pool().await;
    let base = start(pool.clone()).await;
    let email = new_email();
    let code = recovery_code_of_new_account(&base, &email).await;

    let (_, first, second) = tokio::join!(
        hold_account(&pool, &email),
        after_a_while(reset(&base, &email, &code, NEW_PASSWORD)),
        after_a_while(reset(&base, &email, &code, NEW_PASSWORD)),
    );

    let mut statuses = [first.status().as_u16(), second.status().as_u16()];
    statuses.sort_unstable();
    assert_eq!(statuses, [200, 401]);
}

#[tokio::test]
async fn a_login_with_the_old_password_does_not_outlive_a_simultaneous_reset() {
    let pool = migrated_pool().await;
    let base = start(pool.clone()).await;
    let email = new_email();
    let code = recovery_code_of_new_account(&base, &email).await;

    let (_, changed, _) = tokio::join!(
        hold_account(&pool, &email),
        after_a_while(reset(&base, &email, &code, NEW_PASSWORD)),
        after_a_while(after_a_while(log_in(&base, &email, PASSWORD))),
    );

    assert_eq!(changed.status(), 200);
    assert_eq!(count_sessions(&pool, &email).await, 0);
}

#[tokio::test]
async fn reset_says_so_when_the_db_is_unreachable() {
    let base = start(unreachable_pool()).await;

    let response = reset(&base, &new_email(), "AAAA-AAAA-AAAA", NEW_PASSWORD).await;

    assert_refused(response, 503, "db_unavailable").await;
}
