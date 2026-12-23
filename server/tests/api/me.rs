use serde_json::{Value, json};

use crate::client::{assert_refused, cookie_of_new_account, get_me, new_email};
use crate::server::{migrated_pool, start, unreachable_pool};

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
