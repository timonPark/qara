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
    let words = match &basis {
        Basis::Feedback(feedback) => Some(feedback.clone()),
        Basis::Earlier | Basis::LastFeedback => None,
    };
    let revision = revision_of(pool, stage, basis).await?;
    let maker = maker_of(stage.kind).ok_or(ApiError::NotReady)?;
    let materials = Materials::read(pool, stage, revision).await?;
    // 재료를 읽지 못했는데 말만 남으면, 화면은 보내지 못한 줄 알고 같은 말을 또 보낸다.
    if let Some(feedback) = words {
        leave_feedback(pool, stage, &feedback).await?;
    }
    if !(maker.is_ready)(&materials) {
        return Err(ApiError::NotReady);
    }
    Ok((maker, materials))
}

/// 최신 버전을 고쳐 만드는가. 첫 버전이면 고칠 것이 없다.
async fn revision_of(
    pool: &PgPool,
    stage: &OwnStage,
    basis: Basis,
) -> Result<Option<Revision>, ApiError> {
    let feedback = match basis {
        Basis::Earlier => None,
        Basis::Feedback(feedback) => Some(Some(feedback)),
        Basis::LastFeedback => Some(waiting_words(pool, stage.id).await?),
    };
    match (latest_version(pool, stage.id).await?, feedback) {
        (None, None) => Ok(None),
        (None, Some(_)) => Err(ApiError::NoVersions),
        (Some(_), None) => Err(ApiError::HasVersions),
        (Some(_), Some(None)) => Err(ApiError::NothingToAnswer),
        (Some(latest), Some(Some(feedback))) => Ok(Some(Revision {
            latest,
            applied: applied_feedback(pool, stage.id).await?,
            feedback,
        })),
    }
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
