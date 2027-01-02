//! 인스턴스의 여섯 단계와, 저장된 것으로 계산하는 상태와 진행 단계.
mod changed;
mod confirm;
mod content;
mod not_confirmed;
mod own_stage;
mod readiness;
mod status;
mod store;

pub use changed::{Aftermath, ChangedContent, StageChange, made_before, stage_changed};
pub use confirm::confirm_stage;
pub use content::has_agreement;
pub use not_confirmed::NotConfirmed;
pub use own_stage::OwnStage;
pub use readiness::confirms_by_agreements;
pub use status::{CurrentStage, OpenedStage, Stages};
pub use store::{
    begin_change, clear_recheck, create_stages, hold_stages, pass_recheck, stage_id, stages_of,
};
