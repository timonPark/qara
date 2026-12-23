use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::http::header::{HeaderName, SET_COOKIE};
use axum::response::AppendHeaders;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::api_error::ApiError;
use crate::email::Email;
use crate::password::Password;
use crate::recovery_code::RecoveryCode;
use crate::secret_hash::SecretHash;
use crate::sessions::{LoggedInAccount, create_session};

/// 계정의 주소.
pub fn routes() -> Router<PgPool> {
    Router::new()
        .route("/auth/signup", post(sign_up))
        .route("/auth/login", post(log_in))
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

/// 로그인하고 로그인 쿠키를 준다.
async fn log_in(
    State(pool): State<PgPool>,
    body: Result<Json<Credentials>, JsonRejection>,
) -> Result<(StatusCode, AppendHeaders<[(HeaderName, String); 1]>), ApiError> {
    let Json(credentials) = body?;
    let account_id = authenticate(&pool, credentials).await?;
    let cookie = create_session(&pool, account_id).await?.to_cookie();
    Ok((
        StatusCode::NO_CONTENT,
        AppendHeaders([(SET_COOKIE, cookie)]),
    ))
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
