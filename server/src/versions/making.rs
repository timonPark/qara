use serde_json::json;
use sqlx::{PgConnection, PgPool};

use super::maker::Maker;
use super::materials::{Earlier, Materials};
use super::store::insert_version;
use crate::ai::Stage;
use crate::api_error::ApiError;
use crate::conversation::{Speaker, leave_message};
use crate::making::Asking;
use crate::notices::{Notice, Progress, TaskFailure};
use crate::ongoing::TaskTurn;
use crate::stages::{
    ChangedContent, OwnStage, StageChange, begin_change, clear_recheck, made_before, stage_changed,
};

/// 만든 버전을 저장할 곳.
pub struct VersionPlace {
    pool: PgPool,
    stage: OwnStage,
    /// 만들기를 시작할 때 읽은 재료.
    materials: Materials,
}

/// 결과물을 만드는 중. 도중에 버리면 AI 호출이 멈추고 아무것도 남지 않는다.
pub struct Making {
    place: VersionPlace,
    maker: &'static Maker,
    asking: Asking,
}

impl Making {
    /// 이 연결로 AI 를 불러 만든다.
    pub fn new(place: VersionPlace, maker: &'static Maker, asking: Asking) -> Self {
        Self {
            place,
            maker,
            asking,
        }
    }

    /// 끝까지 만들어 버전으로 저장하고, 그 번호나 만들지 못한 까닭을 알린다.
    pub async fn run(self, turn: TaskTurn) {
        let end = self.make(&turn).await;
        turn.finish(end);
    }

    /// AI 의 답을 받는 동안 진행을 알리고, 끝을 돌려준다.
    async fn make(self, turn: &TaskTurn) -> Notice {
        let prompt = (self.maker.compose)(&self.place.materials);
        let tell = |heard: &str| turn.tell(writing(heard.chars().count()));
        let kind = self.place.stage.kind;
        match self.asking.hear(kind, prompt, turn, tell).await {
            Ok(heard) => self.finish(&heard).await,
            Err(end) => end,
        }
    }

    /// 답이 끝까지 왔다. 형식을 검사해 버전으로 저장한다.
    async fn finish(&self, heard: &str) -> Notice {
        let Some(body) = (self.maker.extract)(heard) else {
            return Notice::Failed(BAD_FORMAT);
        };
        if self.place.materials.is_latest(body) {
            return Notice::Failed(UNCHANGED);
        }
        let kept = self.place.keep(body, self.maker).await;
        kept.map_or_else(Notice::failed, |number| {
            Notice::Done(json!({ "number": number }))
        })
    }
}

/// 지금까지 이만큼의 글자를 받았다는 진행. 전체가 얼마인지는 알 수 없다.
pub fn writing(characters: usize) -> Progress {
    Progress {
        step: "writing".to_owned(),
        done: u32::try_from(characters).ok(),
        total: None,
    }
}

/// 답에 온전한 결과물이 없었다.
const BAD_FORMAT: TaskFailure = TaskFailure::Own {
    kind: "bad_format",
    detail: None,
};

/// 최신 버전과 똑같은 것이 왔다.
const UNCHANGED: TaskFailure = TaskFailure::Own {
    kind: "unchanged",
    detail: None,
};

impl VersionPlace {
    /// 이 재료로 만든 버전을 이 단계에 저장한다.
    pub fn new(pool: PgPool, stage: OwnStage, materials: Materials) -> Self {
        Self {
            pool,
            stage,
            materials,
        }
    }

    /// 온전한 결과물을 새 버전으로 저장하고, 대화에 AI 의 말 한 줄을 함께 남긴다. 버전의 번호를 돌려준다.
    async fn keep(&self, body: &str, maker: &Maker) -> Result<i32, ApiError> {
        let mut transaction = begin_change(&self.pool, self.stage.instance_id).await?;
        let feedback = self.materials.feedback();
        let number = insert_version(&mut transaction, self.stage.id, body, feedback).await?;
        let change = self.change_of(self.stage.kind, ChangedContent::Version, maker.unconfirms);
        stage_changed(&mut transaction, change).await?;
        // 피드백으로 고친 버전은 앞 단계의 바뀐 내용을 반영한 것이 아니라, 이 단계의 다시 확인을 그대로 둔다.
        if feedback.is_none() {
            self.compare_sources(&mut transaction).await?;
        }
        let told = told_of(number, maker.next_step);
        leave_message(&mut transaction, self.stage.id, Speaker::Ai, &told).await?;
        transaction.commit().await?;
        Ok(number)
    }

    /// 이 인스턴스의 이 단계에서 이것이 바뀌었다는 것.
    fn change_of(&self, kind: Stage, what: ChangedContent, unconfirms: bool) -> StageChange {
        StageChange {
            instance_id: self.stage.instance_id,
            kind,
            what,
            unconfirms,
        }
    }

    /// 지금의 앞 단계 내용으로 만든 버전이면 다시 확인을 지운다.
    /// 만드는 사이에 바뀌었으면 이 버전에는 그것이 없으니 다시 확인을 표시한다.
    async fn compare_sources(&self, connection: &mut PgConnection) -> Result<(), ApiError> {
        let OwnStage {
            instance_id, kind, ..
        } = self.stage;
        let made_from = &self.materials.earlier;
        let now = Earlier::read(&mut *connection, instance_id, kind).await?;
        let Some((changed, what)) = made_from.changed_until(&now) else {
            return clear_recheck(connection, instance_id, kind).await;
        };
        let change = self.change_of(changed, what, false);
        made_before(connection, change, kind, &made_from.stages).await
    }
}

/// 버전이 생겼다고 대화에 남길 AI 의 말.
fn told_of(number: i32, next_step: &str) -> String {
    let mark = subject_mark(number);
    format!("버전 {number} {mark} 생겼습니다. {next_step}")
}

/// 이 번호를 읽은 말 뒤에 오는 조사. 이, 사, 오, 구로 끝나면 받침이 없다.
fn subject_mark(number: i32) -> &'static str {
    match number % 10 {
        2 | 4 | 5 | 9 => "가",
        _ => "이",
    }
}
