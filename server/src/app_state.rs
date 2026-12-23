use axum::extract::FromRef;
use sqlx::PgPool;

use crate::ai::Ai;
use crate::mailer::Mailer;

/// 요청을 처리하며 함께 쓰는 것.
#[derive(Clone, FromRef)]
pub struct AppState {
    pub pool: PgPool,
    pub mailer: Mailer,
    pub ai: Ai,
}
