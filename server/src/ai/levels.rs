use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::routing::put;
use axum::{Json, Router};
use serde::{Deserialize, Deserializer, Serialize};

use super::Ai;
use super::kinds::{Level, Stage};
use super::store::save_levels;
use crate::api_error::ApiError;
use crate::app_state::AppState;
use crate::sessions::LoggedInAccount;

/// 단계별 답변 수준의 주소.
pub fn routes() -> Router<AppState> {
    Router::new().route("/ai/levels", put(save))
}

/// 단계마다 고른 답변 수준. 문제인식과 문제정의에는 없다.
#[derive(Clone, Copy, Serialize, sqlx::FromRow)]
pub struct Levels {
    #[sqlx(rename = "level_prototype")]
    prototype: Level,
    #[sqlx(rename = "level_prd")]
    prd: Level,
    #[sqlx(rename = "level_trd")]
    trd: Level,
    #[sqlx(rename = "level_design")]
    design: Level,
}

impl Default for Levels {
    /// 고른 적이 없는 계정의 수준. `ai_settings` 의 칸의 처음 값과 같아야 한다.
    fn default() -> Self {
        Self {
            prototype: Level::Default,
            prd: Level::Default,
            trd: Level::Deep,
            design: Level::Default,
        }
    }
}

impl Levels {
    /// 이 단계의 답변 수준. 문제인식과 문제정의는 수준 없이 부른다.
    pub fn of(self, stage: Stage) -> Option<Level> {
        match stage {
            Stage::Problem | Stage::Definition => None,
            Stage::Prototype => Some(self.prototype),
            Stage::Prd => Some(self.prd),
            Stage::Trd => Some(self.trd),
            Stage::Design => Some(self.design),
        }
    }
}

/// 바꿀 답변 수준. 보내지 않은 단계는 저장된 것을 그대로 두고, 답변 수준이 없는 단계는 받지 않는다.
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LevelChange {
    #[serde(deserialize_with = "sent_level")]
    pub prototype: Option<Level>,
    #[serde(deserialize_with = "sent_level")]
    pub prd: Option<Level>,
    #[serde(deserialize_with = "sent_level")]
    pub trd: Option<Level>,
    #[serde(deserialize_with = "sent_level")]
    pub design: Option<Level>,
}

/// 보낸 답변 수준. `null` 을 보내지 않은 것으로 보지 않고 거절한다.
fn sent_level<'de, D: Deserializer<'de>>(value: D) -> Result<Option<Level>, D::Error> {
    Level::deserialize(value).map(Some)
}

/// 보낸 단계의 답변 수준을 저장한다.
async fn save(
    account: LoggedInAccount,
    State(ai): State<Ai>,
    body: Result<Json<LevelChange>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let Json(change) = body?;
    save_levels(&ai.pool, account.id, change).await?;
    Ok(StatusCode::NO_CONTENT)
}
