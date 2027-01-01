use super::maker::Maker;
use super::materials::{Earlier, LatestPrototype, Materials, Revision};
use super::prd_format::{SECTIONS, whole_prd};
use crate::agreements::EarlierAgreement;
use crate::ai::Stage;
use crate::prompt_text::{discarded_section, earlier_section, list, section};

/// PRD 를 쓰는 방법.
pub static PRD: Maker = Maker {
    is_ready: earlier_are_confirmed,
    can_remake: is_marked,
    compose,
    extract: whole_prd,
    next_step: "PRD 를 출력했으니 검토해 주세요. 고칠 점은 대화창에 적어 주시고, 없으면 확정해 주세요.",
    unconfirms: true,
};

/// 앞의 세 단계를 모두 확정했는가. 다시 확인이 표시된 단계는 확정한 것이 아니다.
fn earlier_are_confirmed(materials: &Materials) -> bool {
    materials.earlier.stages.earlier_are_confirmed(Stage::Prd)
}

/// PRD 에 다시 확인이 표시돼 있는가. 앞 단계가 바뀌지 않았으면 다시 쓸 까닭이 없다.
fn is_marked(materials: &Materials) -> bool {
    materials.earlier.stages.needs_recheck(Stage::Prd)
}

/// 무엇을 쓰는가.
const TASK: &str = "\
당신은 제품 기획자입니다. 아래의 합의와 프로토타입으로, 만들려는 앱의 PRD 를 처음부터 끝까지 씁니다.
- 이 PRD 만 읽고도 다른 개발자나 AI 코딩 도구가 개발을 시작할 수 있게 씁니다.
- 합의하지 않은 내용을 정해진 것처럼 쓰지 않습니다. 더 정해야 할 것은 \"확인이 필요한 것\"에 질문으로 남깁니다.
- 프로토타입의 HTML 은 어떤 화면과 흐름인지 보는 데 씁니다. 거기에만 있고 합의에 없는 기능과 예시로 채운 값은 정해진 것이 아닙니다.
- 프로토타입에 준 피드백은 사람이 원한 것이므로 반영합니다.
- 버린 합의는 사람이 하지 않기로 한 것입니다. 요구사항으로 쓰지 않습니다.
- 한국어로 짧고 분명하게 씁니다.";

/// 답의 모양. 어기면 버전이 되지 않는다.
fn rules(instance_name: &str) -> String {
    let sections = SECTIONS.map(|name| format!("`## {name}`")).join(", ");
    format!(
        "\
- PRD 본문만 마크다운으로 답합니다. 앞뒤에 설명이나 코드 울타리를 붙이지 않습니다. 파일을 읽거나 쓰지 않습니다.
- 첫 줄은 `# {instance_name} PRD` 입니다.
- 그다음에 무엇을 만드는지 말하는 결론 한 문장을 한 문단으로 씁니다. 제목, 목록, 표로 쓰지 않습니다.
- 그다음에 여덟 절을 이 이름과 이 순서 그대로 모두 둡니다: {sections}. 이름에 번호나 다른 말을 붙이지 않고, 쓸 것이 없는 절에는 없다고 씁니다.
- 제목, 문단, 목록, 표, 굵은 글자만 씁니다. HTML 태그와 이미지는 쓰지 않습니다."
    )
}

/// PRD 를 써 달라는 글.
fn compose(materials: &Materials) -> String {
    let name = &materials.instance_name;
    let asked = vec![
        section("할 일", TASK),
        section("답의 모양", &rules(name)),
        section("앱의 이름", name),
    ];
    let revision = materials.revision.as_ref().map(revision_sections);
    let sections = [
        asked,
        settled_sections(&materials.earlier),
        revision.unwrap_or_default(),
    ];
    sections.concat().join("\n\n")
}

/// 앞 단계들에서 합의한 것, 버린 합의, 프로토타입.
fn settled_sections(earlier: &Earlier) -> Vec<String> {
    let by_stage = |one: &EarlierAgreement, next: &EarlierAgreement| one.kind == next.kind;
    let agreed = earlier.agreed.chunk_by(by_stage).map(earlier_section);
    let discarded = earlier.discarded.chunk_by(by_stage).map(discarded_section);
    let prototype = earlier.prototype.iter().flat_map(prototype_sections);
    agreed.chain(discarded).chain(prototype).collect()
}

/// 프로토타입의 최신 버전과 지금까지의 피드백.
fn prototype_sections(LatestPrototype { body, feedback, .. }: &LatestPrototype) -> Vec<String> {
    let html = format!("<prototype>\n{body}\n</prototype>");
    vec![
        section("프로토타입의 최신 버전", &html),
        section("프로토타입에 준 피드백", &list(feedback.iter())),
    ]
}

/// 피드백으로 다시 쓸 때 더하는 부탁.
const REVISE: &str = "\
이미 쓴 PRD 를 이번 피드백대로 고쳐, PRD 전체를 다시 씁니다.
- 피드백이 닿는 절을 모두 고칩니다. 한 절에서 고친 것이 다른 절과 어긋나지 않게 합니다.
- 피드백이 닿지 않는 곳은 글자 그대로 둡니다.
- 지금까지의 피드백은 지금의 PRD 에 이미 반영돼 있습니다. 되돌리지 않습니다. 이번 피드백과 어긋나면 이번 피드백을 따릅니다.
- 피드백은 사람이 정한 것입니다. 피드백에 없고 합의하지도 않은 것은 정해진 것처럼 더하지 않습니다.
- 고친 부분만이 아니라, 답의 모양대로 PRD 전체를 처음부터 끝까지 답합니다.";

/// 바뀐 앞 단계의 내용으로 다시 쓸 때 더하는 부탁.
const REWRITE: &str = "\
지금의 PRD 를 쓴 뒤에 위의 앞 단계 내용이 바뀌었습니다. 바뀐 내용을 반영해 PRD 전체를 다시 씁니다.
- 위의 합의, 버린 합의, 프로토타입을 지금의 PRD 와 견주어, 달라진 것이 닿는 절을 모두 고칩니다. 한 절에서 고친 것이 다른 절과 어긋나지 않게 합니다.
- 지금의 PRD 에 지금의 합의와 어긋나는 것이나 버린 합의가 남아 있으면 고치거나 뺍니다. 피드백으로 들어간 것은 합의에 없어도 둡니다.
- 달라진 것이 닿지 않는 곳은 글자 그대로 둡니다.
- 지금까지의 피드백은 지금의 PRD 에 이미 반영돼 있습니다. 되돌리지 않습니다. 위의 합의와 어긋나는 것만 합의를 따릅니다.
- 고친 부분만이 아니라, 답의 모양대로 PRD 전체를 처음부터 끝까지 답합니다.";

/// 고칠 PRD 와 지금까지의 피드백, 그리고 고치는 방법. 이번 피드백이 있으면 그것도 담는다.
fn revision_sections(revision: &Revision) -> Vec<String> {
    let prd = format!("<prd>\n{}\n</prd>", revision.latest.body);
    let how = revision.feedback.as_ref().map_or_else(
        || vec![section("고치는 방법", REWRITE)],
        |feedback| {
            vec![
                section("이번 피드백", feedback),
                section("고치는 방법", REVISE),
            ]
        },
    );
    let written = vec![
        section("지금의 PRD", &prd),
        section("지금까지의 피드백", &list(revision.applied.iter())),
    ];
    [written, how].concat()
}
