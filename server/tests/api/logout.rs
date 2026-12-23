use reqwest::Response;
use reqwest::header::{COOKIE, SET_COOKIE};

use crate::client::{
    PASSWORD, assert_refused, cookie_header, cookie_of_new_account, get_me, log_in, new_email,
};
use crate::server::{migrated_pool, start, unreachable_pool};

/// 쿠키를 실어 로그아웃한다.
async fn log_out(base: &str, cookie: &str) -> Response {
    let request = reqwest::Client::new().post(format!("{base}/auth/logout"));
    request.header(COOKIE, cookie).send().await.unwrap()
}

#[tokio::test]
async fn deletes_only_this_browsers_session() {
    let pool = migrated_pool().await;
    let base = start(pool.clone()).await;
    let email = new_email();
    let cookie = cookie_of_new_account(&base, &email).await;
    let other_browser = cookie_header(&log_in(&base, &email, PASSWORD).await);

    let response = log_out(&base, &cookie).await;

    assert_eq!(response.status(), 204);
    let query = "SELECT count(*) FROM sessions JOIN accounts ON accounts.id = account_id
                 WHERE email = $1";
    let left = sqlx::query_scalar(query).bind(&email).fetch_one(&pool);
    let left: i64 = left.await.unwrap();
    assert_eq!(left, 1);
    assert_eq!(get_me(&base, &cookie).await.status(), 401);
    assert_eq!(get_me(&base, &other_browser).await.status(), 200);
}

#[tokio::test]
async fn tells_the_browser_to_drop_the_cookie() {
    let base = start(migrated_pool().await).await;
    let cookie = cookie_of_new_account(&base, &new_email()).await;

    let header = cookie_header(&log_out(&base, &cookie).await);

    assert_eq!(
        header,
        "qara_session=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0"
    );
}

#[tokio::test]
async fn keeps_the_cookie_when_the_db_is_unreachable() {
    let base = start(unreachable_pool()).await;

    let response = log_out(&base, "qara_session=any").await;

    assert!(response.headers().get(SET_COOKIE).is_none());
    assert_refused(response, 503, "db_unavailable").await;
}

#[tokio::test]
async fn succeeds_even_when_already_logged_out() {
    let base = start(migrated_pool().await).await;
    for cookie in ["", "theme=dark", "qara_session=unknown"] {
        assert_eq!(log_out(&base, cookie).await.status(), 204);
    }
}

// 다른 사이트가 보낸 요청에는 로그인 쿠키가 실리지 않는다. 그때 쿠키를 지우면 남의 로그인을 풀 수 있다.
#[tokio::test]
async fn leaves_the_cookie_alone_when_the_request_has_none() {
    let base = start(migrated_pool().await).await;

    let response = log_out(&base, "theme=dark").await;

    assert_eq!(response.status(), 204);
    assert!(response.headers().get(SET_COOKIE).is_none());
}
