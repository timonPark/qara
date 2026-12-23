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
use crate::app_state::AppState;
use crate::email::Email;
use crate::password::Password;
use crate::secret_hash::SecretHash;
use crate::sessions::{
    LoggedInAccount, SessionToken, create_session, delete_account_sessions, delete_session,
    expired_cookie,
};

/// 계정의 주소.
pub fn routes() -> Router<AppState> {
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

/// 가입하고 바로 로그인한다.
async fn sign_up(
    State(pool): State<PgPool>,
    body: Result<Json<Credentials>, JsonRejection>,
) -> Result<CookieChange, ApiError> {
    let Json(credentials) = body?;
    let email = Email::parse(&credentials.email).ok_or(ApiError::InvalidEmail)?;
    let password = Password::parse(credentials.password).ok_or(ApiError::PasswordTooShort)?;
    let password_hash = password.hash().await;
    let mut transaction = pool.begin().await?;
    let account_id = insert_account(&mut transaction, &email, &password_hash).await?;
    let token = create_session(&mut transaction, account_id).await?;
    transaction.commit().await?;
    Ok(change_cookie(StatusCode::CREATED, token.to_cookie()))
}

/// 계정 한 줄을 만들고 번호를 돌려준다. 같은 이메일이 동시에 들어와도 한 줄만 생기도록 DB 의 중복 없음 제약에 맡긴다.
async fn insert_account(
    transaction: &mut Transaction<'_, Postgres>,
    email: &Email,
    password_hash: &SecretHash,
) -> Result<i64, ApiError> {
    let insert = "INSERT INTO accounts (email, password_hash) VALUES ($1, $2)
                  ON CONFLICT (email) DO NOTHING RETURNING id";
    let insert = sqlx::query_scalar(insert).bind(email).bind(password_hash);
    let id = insert.fetch_optional(&mut **transaction).await?;
    id.ok_or(ApiError::EmailTaken)
}

/// 본문 없이 브라우저의 로그인 쿠키만 바꾸는 답.
pub type CookieChange = (StatusCode, AppendHeaders<[(HeaderName, String); 1]>);

/// 이 쿠키로 바꾸라고 답한다.
pub fn change_cookie(status: StatusCode, cookie: String) -> CookieChange {
    (status, AppendHeaders([(SET_COOKIE, cookie)]))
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
    Ok(change_cookie(StatusCode::NO_CONTENT, token.to_cookie()))
}

/// 로그아웃한다. 쿠키가 없는 요청은 바꿀 것이 없어 성공으로만 답한다.
/// 다른 사이트가 보낸 요청에는 쿠키가 실리지 않으므로, 그때 쿠키를 지우면 남의 로그인을 풀 수 있다.
async fn log_out(State(pool): State<PgPool>, headers: HeaderMap) -> Result<Response, ApiError> {
    let Some(token) = SessionToken::from_headers(&headers) else {
        return Ok(StatusCode::NO_CONTENT.into_response());
    };
    delete_session(&pool, &token).await?;
    Ok(change_cookie(StatusCode::NO_CONTENT, expired_cookie()).into_response())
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
    let email = Email::parse(&credentials.email).ok_or(REFUSED)?;
    let found: Option<(i64, SecretHash)> = sqlx::query_as(select)
        .bind(email)
        .fetch_optional(&mut **transaction)
        .await?;
    let (id, hash) = found.ok_or(REFUSED)?;
    password.matches(hash).await.then_some(id).ok_or(REFUSED)
}

/// 비밀번호를 바꾸고, 그 계정의 로그인 상태와 받아 둔 초기화 코드를 모두 지운다.
/// 일부만 바뀌지 않도록 트랜잭션 안에서만 부르고, 부른 쪽이 커밋한다.
pub async fn change_password(
    transaction: &mut Transaction<'_, Postgres>,
    account_id: i64,
    new_password: &Password,
) -> Result<(), ApiError> {
    let password_hash = new_password.hash().await;
    let update = sqlx::query("UPDATE accounts SET password_hash = $2 WHERE id = $1")
        .bind(account_id)
        .bind(password_hash);
    update.execute(&mut **transaction).await?;
    let delete = sqlx::query("DELETE FROM password_reset_codes WHERE account_id = $1");
    delete.bind(account_id).execute(&mut **transaction).await?;
    delete_account_sessions(transaction, account_id).await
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
