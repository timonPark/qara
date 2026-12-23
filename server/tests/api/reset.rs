use std::time::Duration;

use sqlx::PgPool;
use tokio::time::sleep;

use crate::client::{
    PASSWORD, assert_refused, check_code, cookie_header, cookie_of_new_account, count_sessions,
    get_me, log_in, new_email, request_code, reset, sign_up,
};
use crate::inbox::{Inbox, SENDER, SENDER_PASSWORD};
use crate::server::{
    mail_settings, migrated_pool, start, start_with, start_with_mail, unreachable_pool,
};

const NEW_PASSWORD: &str = "새 비밀번호 5678";

/// 메일을 받는 서버와, 방금 가입해 코드를 받은 계정.
struct Forgotten {
    pool: PgPool,
    base: String,
    inbox: Inbox,
    email: String,
    /// 가입할 때 로그인된 브라우저의 쿠키.
    cookie: String,
    code: String,
}

impl Forgotten {
    /// 가입하고 코드를 받는다.
    async fn new() -> Self {
        let (pool, inbox, email) = (migrated_pool().await, Inbox::open().await, new_email());
        let base = start_with_mail(pool.clone(), &inbox.url).await;
        let cookie = cookie_of_new_account(&base, &email).await;
        request_code(&base, &email).await;
        let code = inbox.last_code_to(&email);
        Self {
            pool,
            base,
            inbox,
            email,
            cookie,
            code,
        }
    }

    /// 받은 코드와 다른 코드.
    fn wrong_code(&self) -> &'static str {
        if self.code == "000000" {
            "111111"
        } else {
            "000000"
        }
    }

    /// 이 코드가 맞는지 물은 답의 상태 코드.
    async fn check(&self, code: &str) -> u16 {
        check_code(&self.base, &self.email, code)
            .await
            .status()
            .as_u16()
    }

    /// 이 코드로 비밀번호를 바꾼 답의 상태 코드.
    async fn reset(&self, code: &str) -> u16 {
        reset(&self.base, &self.email, code, NEW_PASSWORD)
            .await
            .status()
            .as_u16()
    }

    /// 코드를 보낸 지 이만큼 지난 것으로 만든다.
    async fn let_minutes_pass(&self, minutes: i32) {
        let update =
            "UPDATE password_reset_codes SET expires_at = expires_at - make_interval(mins => $2)
                      WHERE account_id = (SELECT id FROM accounts WHERE email = $1)";
        let update = sqlx::query(update).bind(&self.email).bind(minutes);
        assert_eq!(update.execute(&self.pool).await.unwrap().rows_affected(), 1);
    }
}

#[tokio::test]
async fn mails_a_six_digit_code_only_to_the_account() {
    let forgotten = Forgotten::new().await;

    assert_eq!(forgotten.code.len(), 6);
    assert_eq!(forgotten.inbox.mails_to(&forgotten.email).len(), 1);
}

#[tokio::test]
async fn answers_an_unknown_email_the_same_way_without_mailing() {
    let inbox = Inbox::open().await;
    let base = start_with_mail(migrated_pool().await, &inbox.url).await;
    let email = new_email();

    let response = request_code(&base, &email).await;

    assert_eq!(response.status(), 204);
    assert!(inbox.mails_to(&email).is_empty());
    assert_refused(
        request_code(&base, "no-at-sign").await,
        422,
        "invalid_email",
    )
    .await;
}

#[tokio::test]
async fn refuses_an_address_that_cannot_be_mailed_whether_or_not_it_signed_up() {
    let inbox = Inbox::open().await;
    let base = start_with_mail(migrated_pool().await, &inbox.url).await;
    let signed_up = format!("a..{}", new_email());
    sign_up(&base, &signed_up, PASSWORD).await;

    for email in [signed_up, format!("a..{}", new_email())] {
        let response = request_code(&base, &email).await;
        assert_refused(response, 422, "invalid_email").await;
    }
}

#[tokio::test]
async fn says_so_when_the_mail_account_is_missing_whoever_asks() {
    let pool = migrated_pool().await;
    let nowhere = "smtp://127.0.0.1:1";
    for (address, password) in [("", ""), (SENDER, ""), ("", SENDER_PASSWORD)] {
        let base = start_with(pool.clone(), mail_settings(nowhere, address, password)).await;
        assert_everyone_is_refused(&base, "mail_not_configured").await;
    }
}

#[tokio::test]
async fn says_so_when_mail_cannot_be_sent_whoever_asks() {
    let pool = migrated_pool().await;
    let refusing = Inbox::open().await;
    refusing.go_down();
    for url in ["smtp://127.0.0.1:1", &refusing.url] {
        let base = start_with_mail(pool.clone(), url).await;
        assert_everyone_is_refused(&base, "mail_unavailable").await;
    }
}

/// 가입한 이메일이든 아니든 같은 이유로 코드를 보내지 못한다.
async fn assert_everyone_is_refused(base: &str, error: &str) {
    let signed_up = new_email();
    sign_up(base, &signed_up, PASSWORD).await;
    for email in [signed_up, new_email()] {
        assert_refused(request_code(base, &email).await, 503, error).await;
    }
}

#[tokio::test]
async fn failing_to_send_again_keeps_the_code_already_received() {
    let forgotten = Forgotten::new().await;
    forgotten.inbox.go_down();

    let again = request_code(&forgotten.base, &forgotten.email).await;

    assert_refused(again, 503, "mail_unavailable").await;
    assert_eq!(forgotten.check(&forgotten.code).await, 204);
}

#[tokio::test]
async fn a_code_works_only_for_the_account_it_was_sent_to() {
    let forgotten = Forgotten::new().await;
    let other_email = new_email();
    sign_up(&forgotten.base, &other_email, PASSWORD).await;
    request_code(&forgotten.base, &other_email).await;
    // 두 계정의 코드가 우연히 같을 수 있어 다를 때까지 보낸다.
    while forgotten.inbox.last_code_to(&other_email) == forgotten.code {
        request_code(&forgotten.base, &other_email).await;
    }

    let response = reset(&forgotten.base, &other_email, &forgotten.code, NEW_PASSWORD).await;

    assert_refused(response, 401, "invalid_code").await;
}

#[tokio::test]
async fn stores_only_the_code_hash() {
    let forgotten = Forgotten::new().await;

    let select = "SELECT code_hash FROM password_reset_codes
                  JOIN accounts ON accounts.id = account_id WHERE email = $1";
    let select = sqlx::query_scalar(select).bind(&forgotten.email);
    let hash: String = select.fetch_one(&forgotten.pool).await.unwrap();

    assert!(hash.starts_with("$argon2id$"));
}

#[tokio::test]
async fn checking_the_code_does_not_use_it_up() {
    let forgotten = Forgotten::new().await;
    let typed = format!(" {} {} ", &forgotten.code[..3], &forgotten.code[3..]);

    assert_eq!(forgotten.check(&typed).await, 204);
    assert_eq!(forgotten.check(&forgotten.code).await, 204);
    assert_eq!(forgotten.reset(&forgotten.code).await, 204);
}

#[tokio::test]
async fn refuses_a_wrong_code_and_an_unknown_email_the_same_way() {
    let forgotten = Forgotten::new().await;
    let (base, code) = (&forgotten.base, forgotten.code.as_str());
    let unknown_email = new_email();

    for (email, code) in [
        (forgotten.email.as_str(), forgotten.wrong_code()),
        (forgotten.email.as_str(), "short"),
        (unknown_email.as_str(), code),
        ("no-at-sign", code),
    ] {
        assert_refused(check_code(base, email, code).await, 401, "invalid_code").await;
        let response = reset(base, email, code, NEW_PASSWORD).await;
        assert_refused(response, 401, "invalid_code").await;
    }
    let old = log_in(base, &forgotten.email, PASSWORD).await;
    assert_eq!(old.status(), 204);
}

#[tokio::test]
async fn resetting_changes_the_password_and_logs_in_only_this_browser() {
    let forgotten = Forgotten::new().await;
    let (base, email) = (&forgotten.base, &forgotten.email);

    let response = reset(base, email, &forgotten.code, NEW_PASSWORD).await;

    assert_eq!(response.status(), 204);
    assert_eq!(get_me(base, &cookie_header(&response)).await.status(), 200);
    assert_eq!(count_sessions(&forgotten.pool, email).await, 1);
    let other_browser = get_me(base, &forgotten.cookie).await;
    assert_refused(other_browser, 401, "not_logged_in").await;
    let old = log_in(base, email, PASSWORD).await;
    assert_refused(old, 401, "invalid_credentials").await;
    assert_eq!(log_in(base, email, NEW_PASSWORD).await.status(), 204);
}

#[tokio::test]
async fn leaves_other_accounts_logged_in() {
    let forgotten = Forgotten::new().await;
    let other = cookie_of_new_account(&forgotten.base, &new_email()).await;

    forgotten.reset(&forgotten.code).await;

    assert_eq!(get_me(&forgotten.base, &other).await.status(), 200);
}

#[tokio::test]
async fn a_code_works_only_once() {
    let forgotten = Forgotten::new().await;

    assert_eq!(forgotten.reset(&forgotten.code).await, 204);
    assert_eq!(forgotten.reset(&forgotten.code).await, 401);
}

#[tokio::test]
async fn a_code_expires_after_ten_minutes() {
    let forgotten = Forgotten::new().await;

    forgotten.let_minutes_pass(9).await;
    assert_eq!(forgotten.check(&forgotten.code).await, 204);
    forgotten.let_minutes_pass(1).await;

    assert_eq!(forgotten.check(&forgotten.code).await, 401);
    assert_eq!(forgotten.reset(&forgotten.code).await, 401);
}

#[tokio::test]
async fn five_wrong_tries_kill_the_code_until_a_new_one_is_sent() {
    let forgotten = Forgotten::new().await;
    for _ in 0..4 {
        forgotten.check(forgotten.wrong_code()).await;
    }
    assert_eq!(forgotten.check(&forgotten.code).await, 204);

    forgotten.reset(forgotten.wrong_code()).await;

    assert_eq!(forgotten.check(&forgotten.code).await, 401);
    request_code(&forgotten.base, &forgotten.email).await;
    let new_code = forgotten.inbox.last_code_to(&forgotten.email);
    assert_eq!(forgotten.check(&new_code).await, 204);
}

#[tokio::test]
async fn sending_again_replaces_the_code() {
    let forgotten = Forgotten::new().await;
    // 새 코드가 우연히 같을 수 있어 다를 때까지 보낸다.
    while forgotten.inbox.last_code_to(&forgotten.email) == forgotten.code {
        request_code(&forgotten.base, &forgotten.email).await;
    }

    assert_eq!(forgotten.check(&forgotten.code).await, 401);
}

#[tokio::test]
async fn a_short_password_keeps_the_code() {
    let forgotten = Forgotten::new().await;
    let (base, email) = (&forgotten.base, &forgotten.email);

    let short = reset(base, email, &forgotten.code, "1234567").await;

    assert_refused(short, 422, "password_too_short").await;
    assert_eq!(forgotten.reset(&forgotten.code).await, 204);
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
    let forgotten = Forgotten::new().await;

    let (_, first, second) = tokio::join!(
        hold_account(&forgotten.pool, &forgotten.email),
        after_a_while(forgotten.reset(&forgotten.code)),
        after_a_while(forgotten.reset(&forgotten.code)),
    );

    let mut statuses = [first, second];
    statuses.sort_unstable();
    assert_eq!(statuses, [204, 401]);
}

#[tokio::test]
async fn a_login_with_the_old_password_does_not_outlive_a_simultaneous_reset() {
    let forgotten = Forgotten::new().await;
    let (base, email) = (&forgotten.base, &forgotten.email);

    let (_, changed, _) = tokio::join!(
        hold_account(&forgotten.pool, email),
        after_a_while(forgotten.reset(&forgotten.code)),
        after_a_while(after_a_while(log_in(base, email, PASSWORD))),
    );

    assert_eq!(changed, 204);
    assert_eq!(count_sessions(&forgotten.pool, email).await, 1);
}

#[tokio::test]
async fn says_so_when_the_db_is_unreachable() {
    let base = start(unreachable_pool()).await;

    let response = reset(&base, &new_email(), "000000", NEW_PASSWORD).await;

    assert_refused(response, 503, "db_unavailable").await;
}
