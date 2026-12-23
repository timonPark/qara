use crate::client::{PASSWORD, assert_refused, cookie_header, log_in, new_email, sign_up};
use crate::server::{migrated_pool, start, unreachable_pool};

#[tokio::test]
async fn gives_a_cookie_that_scripts_and_other_sites_cannot_use() {
    let base = start(migrated_pool().await).await;
    let email = new_email();
    sign_up(&base, &email, PASSWORD).await;

    let response = log_in(&base, &format!(" {}", email.to_uppercase()), PASSWORD).await;

    assert_eq!(response.status(), 204);
    let cookie = cookie_header(&response);
    for attribute in ["HttpOnly", "SameSite=Lax", "Path=/", "Max-Age=2592000"] {
        assert!(cookie.contains(attribute), "{attribute} 가 없다: {cookie}");
    }
}

#[tokio::test]
async fn refuses_a_wrong_password_and_an_unknown_email_the_same_way() {
    let base = start(migrated_pool().await).await;
    let email = new_email();
    sign_up(&base, &email, PASSWORD).await;

    let wrong_password = log_in(&base, &email, "wrong password").await;
    let unknown_email = log_in(&base, &new_email(), PASSWORD).await;

    assert_refused(wrong_password, 401, "invalid_credentials").await;
    assert_refused(unknown_email, 401, "invalid_credentials").await;
}

#[tokio::test]
async fn stores_only_the_token_hash_for_thirty_days() {
    let pool = migrated_pool().await;
    let base = start(pool.clone()).await;
    let email = new_email();
    sign_up(&base, &email, PASSWORD).await;

    let cookie = cookie_header(&log_in(&base, &email, PASSWORD).await);

    let query = "SELECT token_hash, expires_at = sessions.created_at + interval '30 days'
                 FROM sessions JOIN accounts ON accounts.id = account_id WHERE email = $1
                 ORDER BY sessions.id DESC LIMIT 1";
    let session = sqlx::query_as(query).bind(&email).fetch_one(&pool).await;
    let (token_hash, lasts_thirty_days): (String, bool) = session.unwrap();
    assert!(!cookie.contains(&token_hash));
    assert!(lasts_thirty_days);
}

#[tokio::test]
async fn refuses_malformed_input_like_a_wrong_password() {
    let base = start(migrated_pool().await).await;
    for (email, password) in [("no-at-sign", PASSWORD), ("name@example.com", "short")] {
        let response = log_in(&base, email, password).await;
        assert_refused(response, 401, "invalid_credentials").await;
    }
}

#[tokio::test]
async fn login_says_so_when_the_db_is_unreachable() {
    let base = start(unreachable_pool()).await;

    let response = log_in(&base, &new_email(), PASSWORD).await;

    assert_refused(response, 503, "db_unavailable").await;
}
