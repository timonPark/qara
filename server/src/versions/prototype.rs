use super::maker::Maker;
use super::materials::{Materials, Revision};
use crate::agreements::EarlierAgreement;
use crate::ai::Stage;
use crate::prompt_text::{earlier_section, list, section};

/// 프로토타입을 만드는 방법.
pub static PROTOTYPE: Maker = Maker {
    is_ready: has_definition,
    can_remake: |_| true,
    compose,
    extract,
    next_step: "열어 보고, 고칠 점이 있으면 말해 주세요.",
    unconfirms: false,
};

/// 문제정의에 버리지 않은 합의가 있는가. 문제정의를 확정하지 않았어도 된다.
fn has_definition(materials: &Materials) -> bool {
    let mut earlier = materials.earlier.agreed.iter();
    earlier.any(|one| one.kind == Stage::Definition)
}

/// 무엇을 만드는가.
const TASK: &str = "\
당신은 제품 디자이너입니다. 아래의 합의로, 만들려는 앱을 눌러 볼 수 있는 HTML 프로토타입을 만듭니다.
- 무엇을 만들지는 문제정의 단계의 합의가 정합니다. 문제인식 단계의 합의는 배경이고, 프로토타입 단계의 합의는 화면에 담을 것입니다.
- 합의에 없는 기능을 정해진 것처럼 더하지 않습니다.
- 실제 제품의 화면처럼 그럴듯한 예시를 채우고, 중요한 흐름을 처음부터 끝까지 눌러 볼 수 있게 합니다.
- 화면의 글은 한국어로 씁니다. 휴대폰 너비에서도 옆으로 넘치지 않고, 키보드로도 쓸 수 있게 합니다.";

/// 답의 모양. 어기면 버전이 되지 않거나, 가둔 채로 열었을 때 동작하지 않는다.
const RULES: &str = "\
- 완전한 HTML 문서 하나만 답합니다. `<!DOCTYPE html>` 로 시작해 `</html>` 로 끝내고, 앞뒤에 설명이나 코드 울타리를 붙이지 않습니다.
- CSS 와 자바스크립트는 문서 안에 둡니다. 500줄 안쪽으로 씁니다.
- 바깥 파일과 바깥 주소를 쓰지 않습니다. 스크립트, 스타일, 글꼴, 이미지, 요청, 링크 모두 그렇습니다. 그림이 필요하면 문서 안의 SVG 로 그립니다.
- 화면을 옮길 때는 주소를 바꾸지 않고 스크립트로 보이는 것을 바꿉니다.
- 브라우저 저장소와 쿠키, 새 창, `alert`·`confirm`·`prompt` 를 쓰지 않습니다. 알릴 것은 화면 안에 보입니다.
- 폼은 제출을 스크립트로 받아 처리하고, 주소로 보내지 않습니다.";

/// 프로토타입을 만들어 달라는 글.
fn compose(materials: &Materials) -> String {
    let same_stage = |one: &EarlierAgreement, next: &EarlierAgreement| one.kind == next.kind;
    let earlier = materials.earlier.agreed.chunk_by(same_stage);
    let revision = materials.revision.as_ref().map(revision_sections);
    let agreed = list(materials.agreements.agreed().map(|one| &one.body));
    let sections = [
        vec![
            section("할 일", TASK),
            section("답의 모양", RULES),
            section("앱의 이름", &materials.instance_name),
        ],
        earlier.map(earlier_section).collect(),
        vec![section("프로토타입 단계에서 합의한 것", &agreed)],
        revision.unwrap_or_default(),
    ];
    sections.concat().join("\n\n")
}

/// 피드백으로 고쳐 만들 때 더하는 부탁.
const REVISE: &str = "\
이미 만든 프로토타입을 아래의 피드백대로 고칩니다.
- 피드백이 닿는 곳을 모두 고치고, 닿지 않는 곳은 그대로 둡니다.
- 지금의 프로토타입이 위의 합의와 다른 곳이 있으면 합의에 맞춥니다.
- 고친 부분만이 아니라, 고친 문서 전체를 처음부터 끝까지 답합니다.";

/// 지금의 합의로 처음부터 다시 만들 때 더하는 부탁.
const REMAKE: &str = "\
위의 합의로 프로토타입을 처음부터 다시 만듭니다. 전에 만든 것이 있지만 합의가 바뀌었을 수 있어 보내지 않습니다.
- 지금까지의 피드백은 전에 만든 프로토타입을 보고 사람이 원한 것입니다. 받은 순서대로이며, 모두 반영합니다.
- 피드백끼리 어긋나면 나중 것을 따르고, 피드백이 위의 합의와 어긋나면 합의를 따릅니다.";

/// 고칠 프로토타입과 피드백. 다시 만들 때는 지금까지의 피드백만 담는다.
fn revision_sections(revision: &Revision) -> Vec<String> {
    let Some(feedback) = &revision.feedback else {
        let applied = list(revision.applied.iter());
        return vec![
            section("지금까지의 피드백", &applied),
            section("다시 만드는 방법", REMAKE),
        ];
    };
    vec![
        section("지금의 프로토타입", &revision.latest.body),
        section("이번 피드백", feedback),
        section("고치는 방법", REVISE),
    ]
}

/// 답에서 HTML 문서만 꺼낸다. 앞뒤의 설명과 코드 울타리를 뗀다. 시작이나 끝이 없으면 `None` 이다.
fn extract(answer: &str) -> Option<&str> {
    // 태그는 대소문자를 가리지 않는다. ASCII 만 바꾸므로 글자의 자리는 그대로다.
    let lower = answer.to_ascii_lowercase();
    // 설명글이 `<html>` 을 먼저 말할 수 있어, 더 확실한 `<!DOCTYPE html>` 부터 찾는다.
    let start = lower
        .find("<!doctype html")
        .or_else(|| lower.find("<html"))?;
    let length = lower[start..].rfind(DOCUMENT_END)? + DOCUMENT_END.len();
    Some(&answer[start..start + length])
}

/// 문서의 끝.
const DOCUMENT_END: &str = "</html>";
