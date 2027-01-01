use axum::extract::FromRef;
use sqlx::PgPool;

use crate::ai::Ai;
use crate::downloads::Deliverables;
use crate::mailer::Mailer;
use crate::ongoing::OngoingTasks;

/// 요청을 처리하며 함께 쓰는 것.
#[derive(Clone, FromRef)]
pub struct AppState {
    pub pool: PgPool,
    pub mailer: Mailer,
    pub ai: Ai,
    /// 화면을 벗어나도 서버에서 끝까지 하는 일들.
    pub ongoing: OngoingTasks,
    pub deliverables: Deliverables,
}
