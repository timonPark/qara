//! TRD 단계. 안을 견주는 데 쓰는 표를 둔다.
mod base_scores;
mod families;

pub use base_scores::{BASE_SCORES, CandidateScores, ScoreTable, TableCriterion};
pub use families::{FAMILIES, Family, FamilyTable};
