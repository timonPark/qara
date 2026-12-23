use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::header::{HeaderName, SET_COOKIE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{AppendHeaders, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::api_error::ApiError;
use crate::email::Email;
use crate::password::Password;
use crate::recovery_code::RecoveryCode;
use crate::secret_hash::SecretHash;
use crate::sessions::{
    LoggedInAccount, SessionToken, create_session, delete_session, expired_cookie,
};

/// 계정의 주소.
pub fn routes() -> Router<PgPool> {
    Router::new()
        .route("/auth/signup", post(sign_up))
        .route("/auth/login", post(log_in))
        .route("/auth/logout", post(log_out))
        .route("/auth/me", get(me))
}

/// 가입하거나 로그인할 때 받는 값. 비밀번호가 로그에 찍히지 않도록 Debug 를 붙이지 않는다.
#[derive(Deserialize)]
struct Credentials {
    email: String,
    password: String,
}

/// 가입의 답. 복구 코드의 원문은 여기에서만 나간다.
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

/// 로그인하고 로그인 쿠키를 준다.
async fn log_in(
    State(pool): State<PgPool>,
    body: Result<Json<Credentials>, JsonRejection>,
) -> Result<CookieChange, ApiError> {
    let Json(credentials) = body?;
    let account_id = authenticate(&pool, credentials).await?;
    let token = create_session(&pool, account_id).await?;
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
async fn authenticate(pool: &PgPool, credentials: Credentials) -> Result<i64, ApiError> {
    const REFUSED: ApiError = ApiError::InvalidCredentials;
    let email = Email::parse(&credentials.email).ok_or(REFUSED)?;
    let password = Password::parse(credentials.password).ok_or(REFUSED)?;
    let select = "SELECT id, password_hash FROM accounts WHERE email = $1";
    let found: Option<(i64, SecretHash)> = sqlx::query_as(select)
        .bind(email)
        .fetch_optional(pool)
        .await?;
    let (id, password_hash) = found.ok_or(REFUSED)?;
    if password.matches(password_hash).await {
        Ok(id)
    } else {
        Err(REFUSED)
    }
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
