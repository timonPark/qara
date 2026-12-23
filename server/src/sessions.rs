use axum::extract::FromRequestParts;
use axum::http::HeaderMap;
use axum::http::header::COOKIE;
use axum::http::request::Parts;
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Postgres, Transaction};

use crate::api_error::ApiError;
use crate::app_state::AppState;

const COOKIE_NAME: &str = "qara_session";
const DAYS: i32 = 30;

/// 로그인한 브라우저가 들고 다니는 무작위 토큰의 원문. 로그에 찍히지 않도록 Debug 를 붙이지 않는다.
pub struct SessionToken(String);

impl SessionToken {
    /// 추측할 수 없는 새 토큰을 만든다.
    fn generate() -> Self {
        Self(hex(&rand::random::<[u8; 32]>()))
    }

    /// 요청의 쿠키에서 꺼낸다. 다른 쿠키와 함께 온다.
    pub fn from_headers(headers: &HeaderMap) -> Option<Self> {
        let cookies = headers.get_all(COOKIE).iter();
        cookies
            .filter_map(|header| header.to_str().ok())
            .flat_map(|header| header.split(';'))
            .filter_map(|cookie| cookie.trim().split_once('='))
            .find(|(name, _)| *name == COOKIE_NAME)
            .map(|(_, token)| Self(token.to_owned()))
    }

    /// DB 에 저장할 해시. 추측할 수 없는 무작위 값이라 빠른 해시로 충분하다.
    fn hash(&self) -> String {
        hex(&Sha256::digest(&self.0))
    }

    /// 로그인한 브라우저에 줄 쿠키.
    pub fn to_cookie(&self) -> String {
        cookie(&self.0, i64::from(DAYS) * 24 * 60 * 60)
    }
}

/// 브라우저가 들고 있던 로그인 쿠키를 버리게 하는 쿠키.
pub fn expired_cookie() -> String {
    cookie("", 0)
}

/// 화면의 스크립트가 읽지 못하고 다른 사이트의 요청에 실리지 않는 쿠키.
fn cookie(token: &str, max_age: i64) -> String {
    format!("{COOKIE_NAME}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}")
}

/// 로그인 상태 한 줄을 만들고 토큰을 돌려준다.
pub async fn create_session(
    transaction: &mut Transaction<'_, Postgres>,
    account_id: i64,
) -> Result<SessionToken, ApiError> {
    let token = SessionToken::generate();
    let insert = "INSERT INTO sessions (account_id, token_hash, expires_at)
                  VALUES ($1, $2, now() + make_interval(days => $3))";
    let insert = sqlx::query(insert)
        .bind(account_id)
        .bind(token.hash())
        .bind(DAYS);
    insert.execute(&mut **transaction).await?;
    Ok(token)
}

/// 이 토큰의 로그인 상태만 지운다. 다른 브라우저의 로그인은 그대로 둔다.
pub async fn delete_session(pool: &PgPool, token: &SessionToken) -> Result<(), ApiError> {
    let delete = sqlx::query("DELETE FROM sessions WHERE token_hash = $1").bind(token.hash());
    delete.execute(pool).await?;
    Ok(())
}

/// 이 계정의 로그인 상태를 모두 지운다. 모든 브라우저에서 로그아웃된다.
pub async fn delete_account_sessions(
    transaction: &mut Transaction<'_, Postgres>,
    account_id: i64,
) -> Result<(), ApiError> {
    let delete = sqlx::query("DELETE FROM sessions WHERE account_id = $1").bind(account_id);
    delete.execute(&mut **transaction).await?;
    Ok(())
}

/// 바이트마다 16진수 두 글자로 적는다.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// 요청의 쿠키로 알아낸, 로그인한 계정. 핸들러의 인자로 받으면 로그인하지 않은 요청은 거절된다.
#[derive(sqlx::FromRow)]
pub struct LoggedInAccount {
    #[expect(dead_code, reason = "계정마다 데이터를 나누는 인스턴스 이슈부터 쓴다")]
    pub id: i64,
    pub email: String,
}

impl FromRequestParts<AppState> for LoggedInAccount {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let token = SessionToken::from_headers(&parts.headers).ok_or(ApiError::NotLoggedIn)?;
        let select = "SELECT accounts.id, email
                      FROM sessions JOIN accounts ON accounts.id = account_id
                      WHERE token_hash = $1 AND expires_at > now()";
        let select = sqlx::query_as(select).bind(token.hash());
        let account = select.fetch_optional(&state.pool).await?;
        account.ok_or(ApiError::NotLoggedIn)
    }
}
