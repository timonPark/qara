use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequestParts, State};
use axum::http::header::{COOKIE, SET_COOKIE};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{AppendHeaders, IntoResponse};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::error::ApiError;
use crate::secrets;

const SESSION_COOKIE: &str = "qara_session";
const SESSION_DAYS: i32 = 30;
const MIN_PASSWORD_CHARS: usize = 8;
const MAX_EMAIL_CHARS: usize = 254;

pub fn routes() -> Router<PgPool> {
    Router::new()
        .route("/auth/signup", post(sign_up))
        .route("/auth/login", post(log_in))
        .route("/auth/me", get(me))
}

/// 요청의 쿠키로 알아낸, 로그인한 계정. 핸들러의 인자로 받으면 로그인하지 않은 요청은 401 로 거절된다.
pub struct Account {
    #[expect(dead_code, reason = "계정마다 데이터를 나누는 인스턴스 이슈부터 쓴다")]
    pub id: i64,
    pub email: String,
}

impl FromRequestParts<PgPool> for Account {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, pool: &PgPool) -> Result<Self, ApiError> {
        const NOT_LOGGED_IN: ApiError = ApiError::new(StatusCode::UNAUTHORIZED, "not_logged_in");

        let token = session_token(&parts.headers).ok_or(NOT_LOGGED_IN)?;
        let found: Option<(i64, String)> = sqlx::query_as(
            "SELECT accounts.id, email FROM sessions JOIN accounts ON accounts.id = account_id
             WHERE token_hash = $1 AND expires_at > now()",
        )
        .bind(secrets::hash_token(token))
        .fetch_optional(pool)
        .await?;
        let (id, email) = found.ok_or(NOT_LOGGED_IN)?;
        Ok(Self { id, email })
    }
}

fn session_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|header| header.to_str().ok())
        .flat_map(|header| header.split(';'))
        .filter_map(|cookie| cookie.trim().split_once('='))
        .find_map(|(name, value)| (name == SESSION_COOKIE).then_some(value))
}

// 비밀번호가 로그에 찍히지 않도록 Debug 를 붙이지 않는다.
#[derive(Deserialize)]
struct Credentials {
    email: String,
    password: String,
}

#[derive(Serialize)]
struct NewRecoveryCode {
    recovery_code: String,
}

async fn sign_up(
    State(pool): State<PgPool>,
    body: Result<Json<Credentials>, JsonRejection>,
) -> Result<(StatusCode, Json<NewRecoveryCode>), ApiError> {
    let Json(Credentials { email, password }) = body?;
    let email = normalize_email(&email);
    if !is_email(&email) {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_email",
        ));
    }
    if password.chars().count() < MIN_PASSWORD_CHARS {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "password_too_short",
        ));
    }

    let recovery_code = secrets::new_recovery_code();
    let (password_hash, recovery_code_hash) = tokio::join!(
        secrets::hash(password),
        secrets::hash(secrets::normalize_recovery_code(&recovery_code)),
    );
    let inserted = sqlx::query(
        "INSERT INTO accounts (email, password_hash, recovery_code_hash) VALUES ($1, $2, $3)
         ON CONFLICT (email) DO NOTHING",
    )
    .bind(&email)
    .bind(password_hash)
    .bind(recovery_code_hash)
    .execute(&pool)
    .await?;
    if inserted.rows_affected() == 0 {
        return Err(ApiError::new(StatusCode::CONFLICT, "email_taken"));
    }
    Ok((StatusCode::CREATED, Json(NewRecoveryCode { recovery_code })))
}

async fn log_in(
    State(pool): State<PgPool>,
    body: Result<Json<Credentials>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    const INVALID: ApiError = ApiError::new(StatusCode::UNAUTHORIZED, "invalid_credentials");

    let Json(Credentials { email, password }) = body?;
    let email = normalize_email(&email);
    if !is_email(&email) {
        return Err(INVALID);
    }
    let found: Option<(i64, String)> =
        sqlx::query_as("SELECT id, password_hash FROM accounts WHERE email = $1")
            .bind(&email)
            .fetch_optional(&pool)
            .await?;
    let (account_id, password_hash) = found.ok_or(INVALID)?;
    if !secrets::verify(password, password_hash).await {
        return Err(INVALID);
    }

    let token = secrets::new_token();
    sqlx::query(
        "INSERT INTO sessions (account_id, token_hash, expires_at)
         VALUES ($1, $2, now() + make_interval(days => $3))",
    )
    .bind(account_id)
    .bind(secrets::hash_token(&token))
    .bind(SESSION_DAYS)
    .execute(&pool)
    .await?;

    let max_age = i64::from(SESSION_DAYS) * 24 * 60 * 60;
    let cookie =
        format!("{SESSION_COOKIE}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}");
    Ok((
        StatusCode::NO_CONTENT,
        AppendHeaders([(SET_COOKIE, cookie)]),
    ))
}

#[derive(Serialize)]
struct Me {
    email: String,
}

async fn me(account: Account) -> Json<Me> {
    Json(Me {
        email: account.email,
    })
}

fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

/// 오타를 잡는 정도로만 본다: `이름@도메인.끝` 모양이고 빈칸이 없다.
fn is_email(email: &str) -> bool {
    let Some((name, domain)) = email.split_once('@') else {
        return false;
    };
    !name.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && domain.split('.').all(|label| !label.is_empty())
        && email.chars().count() <= MAX_EMAIL_CHARS
        && !email
            .chars()
            .any(|letter| letter.is_whitespace() || letter.is_control())
}
