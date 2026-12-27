//! 인스턴스의 여섯 단계와, 저장된 것으로 계산하는 상태와 진행 단계.
mod confirm;
mod not_confirmed;
mod own_stage;
mod readiness;
mod status;
mod store;

pub use confirm::confirm_stage;
pub use not_confirmed::NotConfirmed;
pub use own_stage::OwnStage;
pub use status::{CurrentStage, Stages};
pub use store::{create_stages, stage_id, stages_of};
