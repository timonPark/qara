use axum::extract::FromRef;
use sqlx::PgPool;

use crate::ai::Ai;
use crate::downloads::Deliverables;
use crate::mailer::Mailer;
use crate::versions::MakingStages;

/// 요청을 처리하며 함께 쓰는 것.
#[derive(Clone, FromRef)]
pub struct AppState {
    pub pool: PgPool,
    pub mailer: Mailer,
    pub ai: Ai,
    pub making: MakingStages,
    pub deliverables: Deliverables,
}
