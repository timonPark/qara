//! AI 에 보내는 글을 엮을 때 함께 쓰는 조각.
use crate::agreements::EarlierAgreement;
use crate::ai::Stage;

/// 앞 단계 하나에서 합의한 것. 모두 같은 단계의 것이고 하나 이상 있다.
pub fn earlier_section(agreements: &[EarlierAgreement]) -> String {
    let title = format!("앞의 {} 단계에서 합의한 것", name_of(agreements[0].kind));
    section(&title, &list(agreements.iter().map(|one| &one.body)))
}

/// 앞 단계 하나에서 버린 합의. 모두 같은 단계의 것이고 하나 이상 있다.
pub fn discarded_section(agreements: &[EarlierAgreement]) -> String {
    let title = format!("앞의 {} 단계에서 버린 합의", name_of(agreements[0].kind));
    section(&title, &list(agreements.iter().map(|one| &one.body)))
}

/// 단계의 이름.
fn name_of(kind: Stage) -> &'static str {
    match kind {
        Stage::Problem => "문제인식",
        Stage::Definition => "문제정의",
        Stage::Prototype => "프로토타입",
        Stage::Prd => "PRD",
        Stage::Trd => "TRD",
        Stage::Design => "디자인",
    }
}

/// 문장들. 한 줄에 하나씩이다.
pub fn list<'a>(sentences: impl Iterator<Item = &'a String>) -> String {
    let lines: Vec<String> = sentences.map(|sentence| format!("- {sentence}")).collect();
    if lines.is_empty() {
        return "아직 없습니다.".to_owned();
    }
    lines.join("\n")
}

/// 제목을 붙인 묶음 하나.
pub fn section(title: &str, content: &str) -> String {
    format!("# {title}\n\n{content}")
}
