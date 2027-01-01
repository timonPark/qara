use super::materials::Materials;
use super::prd::PRD;
use super::prototype::PROTOTYPE;
use crate::ai::Stage;

/// 단계 종류마다 다른, 결과물을 만드는 방법. 재료만 보고 정하며 저장이나 AI 호출은 모른다.
pub struct Maker {
    /// 시작할 조건이 됐는가.
    pub is_ready: fn(&Materials) -> bool,
    /// 버전이 이미 있어도, 지금의 앞 단계 내용으로 다시 만들 수 있는가.
    pub can_remake: fn(&Materials) -> bool,
    /// AI 에 보낼 글. 재료에 고치는 일이 있으면 그것도 담는다.
    pub compose: fn(&Materials) -> String,
    /// AI 의 답에서 결과물만 꺼낸다. 형식이 틀리면 `None` 이다.
    pub extract: fn(&str) -> Option<&str>,
    /// 버전이 생겼다는 AI 의 말에 이어질, 사람이 할 일.
    pub next_step: &'static str,
    /// 새 버전이 생기면 이 단계의 확정도 푸는가.
    pub unconfirms: bool,
}

/// 이 단계의 결과물을 만드는 방법. 결과물을 만드는 이슈가 자기 것을 넣는다.
pub fn maker_of(kind: Stage) -> Option<&'static Maker> {
    match kind {
        Stage::Prototype => Some(&PROTOTYPE),
        Stage::Prd => Some(&PRD),
        Stage::Problem | Stage::Definition | Stage::Trd | Stage::Design => None,
    }
}
