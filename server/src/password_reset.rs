use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use serde::Deserialize;
use sqlx::{PgPool, Postgres, Transaction};

use crate::accounts::{CookieChange, change_cookie, change_password};
use crate::api_error::ApiError;
use crate::app_state::AppState;
use crate::email::Email;
use crate::mailer::Mailer;
use crate::password::Password;
use crate::reset_code::ResetCode;
use crate::secret_hash::SecretHash;
use crate::sessions::create_session;

/// 이만큼 틀리면 새 코드를 받아야 한다. 숫자 6자리를 하나씩 넣어 보며 맞히지 못하게 한다.
const MAX_FAILED_ATTEMPTS: i16 = 5;

/// 메일로 받은 코드로 비밀번호를 다시 정하는 주소.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/auth/reset-code", post(send_code))
        .route("/auth/reset-code/check", post(check_code))
        .route("/auth/reset", post(reset_password))
}

/// 코드를 받을 이메일.
#[derive(Deserialize)]
struct CodeRequest {
    email: String,
}

/// 이메일과 그 이메일로 받은 코드.
#[derive(Deserialize)]
struct ReceivedCode {
    email: String,
    code: String,
}

/// 받은 코드와 새 비밀번호.
#[derive(Deserialize)]
struct PasswordReset {
    #[serde(flatten)]
    received: ReceivedCode,
    new_password: String,
}

/// 새 코드를 메일로 보낸다. 가입하지 않은 이메일이면 메일 서버만 확인하고 똑같이 답해, 가입했는지를 알리지 않는다.
async fn send_code(
    State(pool): State<PgPool>,
    State(mailer): State<Mailer>,
    body: Result<Json<CodeRequest>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let Json(request) = body?;
    let email = Email::parse(&request.email).ok_or(ApiError::InvalidEmail)?;
    let sender = mailer.require_sender()?;
    let code = ResetCode::generate();
    let message = sender.write_reset_code(&email, &code)?;
    if let Some(account_id) = find_account(&pool, &email).await? {
        // 보내지 못했을 때 앞서 받은 코드를 계속 쓸 수 있도록, 보낸 뒤에 바꾼다.
        sender.send(message).await?;
        store_code(&pool, account_id, &code).await?;
    } else {
        sender.check().await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// 이 이메일로 가입한 계정의 번호.
async fn find_account(pool: &PgPool, email: &Email) -> Result<Option<i64>, ApiError> {
    let select = sqlx::query_scalar("SELECT id FROM accounts WHERE email = $1").bind(email);
    Ok(select.fetch_optional(pool).await?)
}

/// 이 계정의 코드를 저장한다. 앞서 보낸 코드는 못 쓰게 된다.
async fn store_code(pool: &PgPool, account_id: i64, code: &ResetCode) -> Result<(), ApiError> {
    let upsert = "INSERT INTO password_reset_codes (account_id, code_hash, expires_at)
                  VALUES ($1, $2, now() + interval '10 minutes')
                  ON CONFLICT (account_id) DO UPDATE
                  SET code_hash = EXCLUDED.code_hash, expires_at = EXCLUDED.expires_at,
                      created_at = now(), failed_attempts = 0";
    let upsert = sqlx::query(upsert).bind(account_id).bind(code.hash().await);
    upsert.execute(pool).await?;
    Ok(())
}

/// 코드가 맞는지만 알려 준다. 새 비밀번호를 정할 때 다시 확인하므로 코드는 그대로 남는다.
async fn check_code(
    State(pool): State<PgPool>,
    body: Result<Json<ReceivedCode>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let Json(received) = body?;
    begin_with_code(&pool, &received).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// 코드를 쓰고 비밀번호를 바꾼 뒤, 이 브라우저만 로그인한다.
async fn reset_password(
    State(pool): State<PgPool>,
    body: Result<Json<PasswordReset>, JsonRejection>,
) -> Result<CookieChange, ApiError> {
    let Json(reset) = body?;
    let password = Password::parse(reset.new_password).ok_or(ApiError::PasswordTooShort)?;
    let (mut transaction, account_id) = begin_with_code(&pool, &reset.received).await?;
    change_password(&mut transaction, account_id, &password).await?;
    let token = create_session(&mut transaction, account_id).await?;
    transaction.commit().await?;
    Ok(change_cookie(StatusCode::NO_CONTENT, token.to_cookie()))
}

/// 코드가 맞으면 그 계정을 잠근 트랜잭션과 계정 번호를 돌려준다. 틀리면 틀린 횟수를 남기고 거절한다.
async fn begin_with_code(
    pool: &PgPool,
    received: &ReceivedCode,
) -> Result<(Transaction<'static, Postgres>, i64), ApiError> {
    let email = Email::parse(&received.email).ok_or(ApiError::InvalidCode)?;
    let code = ResetCode::parse(&received.code).ok_or(ApiError::InvalidCode)?;
    let mut transaction = pool.begin().await?;
    let usable = lock_usable_code(&mut transaction, &email).await?;
    let (account_id, hash) = usable.ok_or(ApiError::InvalidCode)?;
    if code.matches(hash).await {
        return Ok((transaction, account_id));
    }
    count_failure(&mut transaction, account_id).await?;
    transaction.commit().await?;
    Err(ApiError::InvalidCode)
}

/// 아직 쓸 수 있는 코드의 계정 번호와 해시. 같은 코드를 동시에 두 번 쓰지 못하게 줄을 잠근다.
async fn lock_usable_code(
    transaction: &mut Transaction<'_, Postgres>,
    email: &Email,
) -> Result<Option<(i64, SecretHash)>, ApiError> {
    let select = "SELECT account_id, code_hash
                  FROM password_reset_codes JOIN accounts ON accounts.id = account_id
                  WHERE email = $1 AND expires_at > now() AND failed_attempts < $2
                  FOR UPDATE";
    let select = sqlx::query_as(select).bind(email).bind(MAX_FAILED_ATTEMPTS);
    Ok(select.fetch_optional(&mut **transaction).await?)
}

/// 틀린 횟수를 하나 늘린다.
async fn count_failure(
    transaction: &mut Transaction<'_, Postgres>,
    account_id: i64,
) -> Result<(), ApiError> {
    let update = "UPDATE password_reset_codes SET failed_attempts = failed_attempts + 1
                  WHERE account_id = $1";
    let update = sqlx::query(update).bind(account_id);
    update.execute(&mut **transaction).await?;
    Ok(())
}
