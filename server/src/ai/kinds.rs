use serde::{Deserialize, Serialize};

/// AI 종류.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
pub enum Provider {
    Claude,
    Openai,
    Gemini,
    Local,
}

/// 연결 방식.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
pub enum Method {
    Subscription,
    Api,
    Local,
}

/// 단계 종류. 순서대로다.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, sqlx::Type,
)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
pub enum Stage {
    Problem,
    Definition,
    Prototype,
    Prd,
    Trd,
    Design,
}

impl Stage {
    /// 여섯 단계. 순서대로다.
    pub const ALL: [Self; 6] = [
        Self::Problem,
        Self::Definition,
        Self::Prototype,
        Self::Prd,
        Self::Trd,
        Self::Design,
    ];
}

/// 답변 수준.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
pub enum Level {
    Default,
    Deep,
}
