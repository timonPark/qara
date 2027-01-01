use sqlx::PgPool;

use super::basis::Basis;
use super::maker::{Maker, maker_of};
use super::materials::{Materials, Revision};
use super::store::{latest_version, versions_of};
use crate::api_error::ApiError;
use crate::conversation::{Speaker, leave_message, waiting_words};
use crate::stages::{OwnStage, begin_change};

/// 이 단계의 결과물을 만드는 방법과 재료. 지금 만들 수 없으면 거절한다.
/// 부르는 쪽이 이 단계에서 만들 차례를 잡고 부른다. 그래야 여기서 읽은 최신 버전이 저장할 때도 최신이다.
pub async fn prepare(
    pool: &PgPool,
    stage: &OwnStage,
    basis: Basis,
) -> Result<(&'static Maker, Materials), ApiError> {
    let words = basis.new_words();
    let revision = revision_of(pool, stage.id, basis).await?;
    let maker = maker_of(stage.kind).ok_or(ApiError::NotReady)?;
    let materials = Materials::read(pool, stage, revision).await?;
    // 재료를 읽지 못했는데 말만 남으면, 화면은 보내지 못한 줄 알고 같은 말을 또 보낸다.
    if let Some(feedback) = words {
        leave_feedback(pool, stage, &feedback).await?;
    }
    check_ready(maker, &materials)?;
    Ok((maker, materials))
}

/// 지금 시작할 수 없으면 까닭을 알리고 거절한다.
fn check_ready(maker: &Maker, materials: &Materials) -> Result<(), ApiError> {
    if materials.is_remake() && !(maker.can_remake)(materials) {
        return Err(ApiError::HasVersions);
    }
    if !(maker.is_ready)(materials) {
        return Err(ApiError::NotReady);
    }
    Ok(())
}

/// 최신 버전에 이어 만드는가. 첫 버전이면 없다.
async fn revision_of(
    pool: &PgPool,
    stage_id: i64,
    basis: Basis,
) -> Result<Option<Revision>, ApiError> {
    let Some(latest) = latest_version(pool, stage_id).await? else {
        let first = basis.can_be_first().then_some(None);
        return first.ok_or(ApiError::NoVersions);
    };
    let feedback = feedback_of(pool, stage_id, basis).await?;
    let applied = applied_feedback(pool, stage_id).await?;
    Ok(Some(Revision {
        latest,
        applied,
        feedback,
    }))
}

/// 버전이 있을 때 이번에 반영할 피드백. 앞 단계의 내용으로 다시 만들면 없다.
async fn feedback_of(
    pool: &PgPool,
    stage_id: i64,
    basis: Basis,
) -> Result<Option<String>, ApiError> {
    match basis {
        Basis::EarlierIfFirst => Err(ApiError::HasVersions),
        Basis::Earlier => Ok(None),
        Basis::Feedback(feedback) => Ok(Some(feedback)),
        Basis::LastFeedback => waiting_feedback(pool, stage_id).await.map(Some),
    }
}

/// 대화에 남아 있는, 아직 버전이 되지 못한 피드백. 없으면 거절한다.
async fn waiting_feedback(pool: &PgPool, stage_id: i64) -> Result<String, ApiError> {
    let waiting = waiting_words(pool, stage_id).await?;
    waiting.ok_or(ApiError::NothingToAnswer)
}

/// 이 단계에서 이미 버전이 된 피드백들. 받은 순서대로다.
async fn applied_feedback(pool: &PgPool, stage_id: i64) -> Result<Vec<String>, ApiError> {
    let versions = versions_of(pool, stage_id).await?.into_iter();
    Ok(versions.filter_map(|one| one.feedback).collect())
}

/// 피드백을 사람의 말로 대화에 남긴다. 버전이 생기지 않아도 남아 있어 다시 쓸 수 있다.
async fn leave_feedback(pool: &PgPool, stage: &OwnStage, feedback: &str) -> Result<(), ApiError> {
    let mut transaction = begin_change(pool, stage.instance_id).await?;
    leave_message(&mut transaction, stage.id, Speaker::Person, feedback).await?;
    Ok(transaction.commit().await?)
}
