use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::header::{HeaderName, SET_COOKIE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{AppendHeaders, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Postgres, Transaction};

use crate::api_error::ApiError;
use crate::email::Email;
use crate::password::Password;
use crate::recovery_code::RecoveryCode;
use crate::secret_hash::SecretHash;
use crate::sessions::{
    LoggedInAccount, SessionToken, create_session, delete_account_sessions, delete_session,
    expired_cookie,
};

/// 계정의 주소.
pub fn routes() -> Router<PgPool> {
    Router::new()
        .route("/auth/signup", post(sign_up))
        .route("/auth/login", post(log_in))
        .route("/auth/logout", post(log_out))
        .route("/auth/reset", post(reset_password))
        .route("/auth/me", get(me))
}

/// 가입하거나 로그인할 때 받는 값. 비밀번호가 로그에 찍히지 않도록 Debug 를 붙이지 않는다.
#[derive(Deserialize)]
struct Credentials {
    email: String,
    password: String,
}

/// 가입과 초기화의 답. 복구 코드의 원문은 여기에서만 나간다.
#[derive(Serialize)]
struct NewRecoveryCode {
    recovery_code: String,
}

/// 가입한다. 로그인은 사용자가 복구 코드를 보관한 뒤에 따로 한다.
async fn sign_up(
    State(pool): State<PgPool>,
    body: Result<Json<Credentials>, JsonRejection>,
) -> Result<(StatusCode, Json<NewRecoveryCode>), ApiError> {
    let Json(credentials) = body?;
    let email = Email::parse(&credentials.email).ok_or(ApiError::InvalidEmail)?;
    let password = Password::parse(credentials.password).ok_or(ApiError::PasswordTooShort)?;
    let recovery_code = RecoveryCode::generate();
    let (password_hash, recovery_code_hash) = tokio::join!(password.hash(), recovery_code.hash());
    insert_account(&pool, &email, &password_hash, &recovery_code_hash).await?;
    let recovery_code = recovery_code.formatted();
    Ok((StatusCode::CREATED, Json(NewRecoveryCode { recovery_code })))
}

/// 계정 한 줄을 만든다. 같은 이메일이 동시에 들어와도 한 줄만 생기도록 DB 의 중복 없음 제약에 맡긴다.
async fn insert_account(
    pool: &PgPool,
    email: &Email,
    password_hash: &SecretHash,
    recovery_code_hash: &SecretHash,
) -> Result<(), ApiError> {
    let insert = "INSERT INTO accounts (email, password_hash, recovery_code_hash)
                  VALUES ($1, $2, $3) ON CONFLICT (email) DO NOTHING";
    let insert = sqlx::query(insert)
        .bind(email)
        .bind(password_hash)
        .bind(recovery_code_hash);
    match insert.execute(pool).await?.rows_affected() {
        0 => Err(ApiError::EmailTaken),
        _ => Ok(()),
    }
}

/// 본문 없이 브라우저의 로그인 쿠키만 바꾸는 답.
type CookieChange = (StatusCode, AppendHeaders<[(HeaderName, String); 1]>);

/// 이 쿠키로 바꾸라고 답한다.
fn change_cookie(cookie: String) -> CookieChange {
    let headers = AppendHeaders([(SET_COOKIE, cookie)]);
    (StatusCode::NO_CONTENT, headers)
}

/// 로그인하고 로그인 쿠키를 준다. 확인부터 로그인 상태를 만들 때까지 한 트랜잭션으로 묶어,
/// 그사이 비밀번호가 바뀌어도 옛 비밀번호로 만든 로그인이 남지 않게 한다.
async fn log_in(
    State(pool): State<PgPool>,
    body: Result<Json<Credentials>, JsonRejection>,
) -> Result<CookieChange, ApiError> {
    let Json(credentials) = body?;
    let mut transaction = pool.begin().await?;
    let account_id = authenticate(&mut transaction, credentials).await?;
    let token = create_session(&mut transaction, account_id).await?;
    transaction.commit().await?;
    Ok(change_cookie(token.to_cookie()))
}

/// 로그아웃한다. 쿠키가 없는 요청은 바꿀 것이 없어 성공으로만 답한다.
/// 다른 사이트가 보낸 요청에는 쿠키가 실리지 않으므로, 그때 쿠키를 지우면 남의 로그인을 풀 수 있다.
async fn log_out(State(pool): State<PgPool>, headers: HeaderMap) -> Result<Response, ApiError> {
    let Some(token) = SessionToken::from_headers(&headers) else {
        return Ok(StatusCode::NO_CONTENT.into_response());
    };
    delete_session(&pool, &token).await?;
    Ok(change_cookie(expired_cookie()).into_response())
}

/// 이메일과 비밀번호가 맞는지 보고 계정의 번호를 돌려준다. 무엇이 틀렸는지는 알리지 않는다.
/// 트랜잭션이 끝날 때까지 비밀번호가 바뀌지 않게 잠근다. 로그인끼리는 서로 막지 않는다.
async fn authenticate(
    transaction: &mut Transaction<'_, Postgres>,
    credentials: Credentials,
) -> Result<i64, ApiError> {
    const REFUSED: ApiError = ApiError::InvalidCredentials;
    let password = Password::parse(credentials.password).ok_or(REFUSED)?;
    let select = "SELECT id, password_hash FROM accounts WHERE email = $1 FOR SHARE";
    let (id, hash) = find_secret(transaction, select, &credentials.email).await?;
    password.matches(hash).await.then_some(id).ok_or(REFUSED)
}

/// 이메일로 계정의 번호와, 견줄 해시를 찾는다. 이메일이 틀린 것도 다른 값이 틀린 것과 똑같이 거절한다.
async fn find_secret(
    transaction: &mut Transaction<'_, Postgres>,
    select: &'static str,
    email: &str,
) -> Result<(i64, SecretHash), ApiError> {
    let email = Email::parse(email).ok_or(ApiError::InvalidCredentials)?;
    let select = sqlx::query_as(select).bind(email);
    let found = select.fetch_optional(&mut **transaction).await?;
    found.ok_or(ApiError::InvalidCredentials)
}

/// 초기화할 때 받는 값. 원문이 로그에 찍히지 않도록 Debug 를 붙이지 않는다.
#[derive(Deserialize)]
struct PasswordReset {
    email: String,
    recovery_code: String,
    new_password: String,
}

/// 복구 코드로 비밀번호를 초기화한다. 로그인은 사용자가 새 복구 코드를 보관한 뒤에 따로 한다.
async fn reset_password(
    State(pool): State<PgPool>,
    body: Result<Json<PasswordReset>, JsonRejection>,
) -> Result<Json<NewRecoveryCode>, ApiError> {
    let Json(reset) = body?;
    let new_password = Password::parse(reset.new_password).ok_or(ApiError::PasswordTooShort)?;
    let mut transaction = pool.begin().await?;
    let account_id = recover_account(&mut transaction, &reset.email, &reset.recovery_code).await?;
    let recovery_code = change_password(&mut transaction, account_id, &new_password).await?;
    transaction.commit().await?;
    let recovery_code = recovery_code.formatted();
    Ok(Json(NewRecoveryCode { recovery_code }))
}

/// 이메일과 복구 코드가 맞는지 보고 계정의 번호를 돌려준다. 무엇이 틀렸는지는 알리지 않는다.
/// 같은 코드를 동시에 두 번 쓰지 못하도록 트랜잭션이 끝날 때까지 계정을 잠근다.
async fn recover_account(
    transaction: &mut Transaction<'_, Postgres>,
    email: &str,
    code: &str,
) -> Result<i64, ApiError> {
    const REFUSED: ApiError = ApiError::InvalidCredentials;
    let code = RecoveryCode::parse(code).ok_or(REFUSED)?;
    let select = "SELECT id, recovery_code_hash FROM accounts WHERE email = $1 FOR UPDATE";
    let (id, hash) = find_secret(transaction, select, email).await?;
    code.matches(hash).await.then_some(id).ok_or(REFUSED)
}

/// 비밀번호를 바꾸고, 그 계정의 로그인 상태를 모두 지우고, 새 복구 코드를 돌려준다. 쓰던 코드는 폐기된다.
/// 일부만 바뀌지 않도록 트랜잭션 안에서만 부르고, 부른 쪽이 커밋한다.
pub async fn change_password(
    transaction: &mut Transaction<'_, Postgres>,
    account_id: i64,
    new_password: &Password,
) -> Result<RecoveryCode, ApiError> {
    let recovery_code = RecoveryCode::generate();
    let (password_hash, recovery_code_hash) =
        tokio::join!(new_password.hash(), recovery_code.hash());
    let update = "UPDATE accounts SET password_hash = $2, recovery_code_hash = $3 WHERE id = $1";
    let update = sqlx::query(update)
        .bind(account_id)
        .bind(password_hash)
        .bind(recovery_code_hash);
    update.execute(&mut **transaction).await?;
    delete_account_sessions(transaction, account_id).await?;
    Ok(recovery_code)
}

/// `GET /auth/me` 의 답.
#[derive(Serialize)]
struct Me {
    email: String,
}

/// 로그인한 계정이 누구인지 알린다.
async fn me(account: LoggedInAccount) -> Json<Me> {
    let email = account.email;
    Json(Me { email })
}
