use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgExecutor};

use super::sentence::Sentence;
use crate::ai::Stage;
use crate::api_error::ApiError;

/// 합의의 상태.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
pub enum AgreementState {
    Agreed,
    /// 버렸다. 지우지 않고 남긴다.
    Discarded,
}

/// 합의 하나.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, sqlx::FromRow)]
pub struct Agreement {
    pub id: i64,
    pub body: String,
    pub state: AgreementState,
    #[serde(flatten)]
    #[sqlx(flatten)]
    pub origin: Origin,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 합의가 나온 제안. 어느 AI 의 말의 몇 번째인가. 문장을 고쳐도 바뀌지 않는다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize, sqlx::FromRow)]
pub struct Origin {
    pub message_id: i64,
    /// 1부터다.
    pub proposal_no: i16,
}

/// 이 제안의 문장을 이 단계의 합의로 기록한다. 이미 합의한 제안이면 아무것도 바꾸지 않고 그 합의를 돌려준다.
/// 버린 합의가 나온 제안이면 그 합의를 되살린다. 문장은 버릴 때의 것 그대로다.
pub async fn record(
    connection: &mut PgConnection,
    stage_id: i64,
    origin: Origin,
    sentence: &Sentence,
) -> Result<Agreement, ApiError> {
    let insert = "INSERT INTO agreements (stage_id, body, state, message_id, proposal_no)
                  VALUES ($1, $2, $3, $4, $5)
                  ON CONFLICT (message_id, proposal_no) DO UPDATE SET state = excluded.state,
                      updated_at = CASE agreements.state WHEN excluded.state
                          THEN agreements.updated_at ELSE excluded.updated_at END
                  RETURNING id, body, state, message_id, proposal_no, created_at, updated_at";
    let insert = sqlx::query_as(insert)
        .bind(stage_id)
        .bind(sentence.as_str());
    let insert = insert.bind(AgreementState::Agreed);
    let insert = insert.bind(origin.message_id).bind(origin.proposal_no);
    Ok(insert.fetch_one(connection).await?)
}

/// 바꾸려고 붙든 합의와, 그 합의가 있는 단계의 종류.
#[derive(sqlx::FromRow)]
pub struct Held {
    #[sqlx(flatten)]
    pub agreement: Agreement,
    pub kind: Stage,
}

/// 이 인스턴스의 이 번호의 합의. 트랜잭션이 끝날 때까지 다른 요청이 바꾸지 못하게 붙든다.
/// 다른 인스턴스의 합의는 없는 번호와 똑같이 "없음"이다.
pub async fn hold(
    connection: &mut PgConnection,
    instance_id: i64,
    id: i64,
) -> Result<Held, ApiError> {
    let select = "SELECT agreements.*, kind FROM agreements JOIN stages ON stages.id = stage_id
                  WHERE instance_id = $1 AND agreements.id = $2 FOR UPDATE OF agreements";
    let select = sqlx::query_as(select).bind(instance_id).bind(id);
    let found = select.fetch_optional(connection).await?;
    found.ok_or(ApiError::NotFound)
}

/// 바꾼 문장과 상태를 저장하고, 저장된 합의를 돌려준다.
pub async fn save(connection: &mut PgConnection, after: &Agreement) -> Result<Agreement, ApiError> {
    let update = "UPDATE agreements SET body = $2, state = $3, updated_at = now() WHERE id = $1
                  RETURNING id, body, state, message_id, proposal_no, created_at, updated_at";
    let update = sqlx::query_as(update).bind(after.id).bind(&after.body);
    Ok(update.bind(after.state).fetch_one(connection).await?)
}

/// 한 단계의 합의들. 버린 것도 들어 있고, 기록한 순서(번호의 순서)다. 화면도 번호로 놓는다.
#[derive(Default, Serialize)]
#[serde(transparent)]
pub struct StageAgreements(Vec<Agreement>);

impl StageAgreements {
    /// 이 단계의 합의를 읽는다.
    pub async fn read(executor: impl PgExecutor<'_>, stage_id: i64) -> Result<Self, ApiError> {
        let select = "SELECT id, body, state, message_id, proposal_no, created_at, updated_at
                      FROM agreements WHERE stage_id = $1 ORDER BY id";
        let select = sqlx::query_as(select).bind(stage_id);
        Ok(Self(select.fetch_all(executor).await?))
    }

    /// 버리지 않은 합의들.
    pub fn agreed(&self) -> impl Iterator<Item = &Agreement> {
        self.in_state(AgreementState::Agreed)
    }

    /// 버린 합의들.
    pub fn discarded(&self) -> impl Iterator<Item = &Agreement> {
        self.in_state(AgreementState::Discarded)
    }

    /// 이 상태인 합의들.
    fn in_state(&self, state: AgreementState) -> impl Iterator<Item = &Agreement> {
        self.0
            .iter()
            .filter(move |agreement| agreement.state == state)
    }

    /// 이 제안에서 나온 합의의 상태. 합의한 적이 없으면 없다.
    pub fn state_of(&self, origin: Origin) -> Option<AgreementState> {
        let found = self.0.iter().find(|agreement| agreement.origin == origin);
        found.map(|agreement| agreement.state)
    }
}

/// 앞 단계에서 합의한 문장 하나.
#[derive(Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct EarlierAgreement {
    pub kind: Stage,
    pub body: String,
}

impl EarlierAgreement {
    /// 이 인스턴스에서 이 단계보다 앞선 단계들의 합의. 버린 것은 뺀다. 단계의 순서대로, 한 단계 안에서는 기록한 순서대로다.
    pub async fn read(
        executor: impl PgExecutor<'_>,
        instance_id: i64,
        before: Stage,
    ) -> Result<Vec<Self>, ApiError> {
        Self::in_state(executor, instance_id, before, AgreementState::Agreed).await
    }

    /// 이 단계보다 앞선 단계들의 버린 합의. 순서는 `read` 와 같다.
    pub async fn read_discarded(
        executor: impl PgExecutor<'_>,
        instance_id: i64,
        before: Stage,
    ) -> Result<Vec<Self>, ApiError> {
        Self::in_state(executor, instance_id, before, AgreementState::Discarded).await
    }

    /// 앞선 단계들에서 이 상태인 합의들.
    async fn in_state(
        executor: impl PgExecutor<'_>,
        instance_id: i64,
        before: Stage,
        state: AgreementState,
    ) -> Result<Vec<Self>, ApiError> {
        let select = "SELECT kind, body FROM agreements JOIN stages ON stages.id = stage_id
                      WHERE instance_id = $1 AND state = $2 ORDER BY agreements.id";
        let select = sqlx::query_as(select).bind(instance_id);
        let all: Vec<Self> = select.bind(state).fetch_all(executor).await?;
        let mut earlier: Vec<Self> = all.into_iter().filter(|one| one.kind < before).collect();
        earlier.sort_by_key(|one| one.kind);
        Ok(earlier)
    }
}
