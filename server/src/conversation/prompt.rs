use super::messages::{Message, Speaker};
use crate::agreements::{EarlierAgreement, PROPOSAL_MARK, StageAgreements};
use crate::ai::Stage;

/// 어느 단계에서나 AI 에게 하는 부탁. 물을 질문의 내용과 순서는 정하지 않는다.
const INSTRUCTIONS: &str = "\
- 앱을 만들려는 사람과 대화하며 그 사람의 생각을 함께 정리합니다.
- 앞에서 들은 말을 짧게 받아 준 뒤, 이 단계의 목적에 아직 모자란 것을 한 번에 하나만 묻습니다.
- 이미 들은 것을 다시 묻지 않고, 사람이 말하지 않은 사실을 지어내지 않습니다.
- 이 단계의 목적을 벗어나 화면, 기능, 기술을 먼저 제안하지 않습니다.
- 한국어로 서너 문장 안에서 답합니다. 화면이 글자를 그대로 보여 주므로 마크다운이나 HTML 로 꾸미지 않습니다.
- 파일을 읽거나 도구를 쓰지 않습니다. 대화에 이어질 AI 의 다음 말만 적고, 누가 한 말인지 나타내는 표시는 적지 않습니다.";

/// 합의로 삼을 문장을 제안하는 방법. 표기가 어긋나면 화면에서 제안으로 보이지 않는다.
fn how_to_propose() -> String {
    format!(
        "\
- 사람이 한 말에서 분명해진 것 가운데 합의로 남길 만한 것이 있으면, 답의 맨 끝에 한 줄에 하나씩 적습니다. 없으면 적지 않습니다.
- 그 줄은 `{PROPOSAL_MARK} 문장` 처럼 {PROPOSAL_MARK} 으로 시작합니다. 앞에 목록 기호나 번호를 붙이지 않고, 다른 곳에는 {PROPOSAL_MARK} 을 쓰지 않습니다.
- 제안 하나는 그것만 읽어도 뜻이 통하는 짧은 문장 하나입니다. 사람이 말하지 않은 것을 정해진 것처럼 적지 않습니다.
- 사람이 제안을 눌러야 합의가 됩니다. 이미 제안했거나, 합의했거나, 버린 것과 같은 내용은 다시 제안하지 않습니다.
- 위의 문장 수에는 제안을 세지 않습니다."
    )
}

/// AI 와 말로만 대화하는 단계의 목적. 다른 단계는 말을 받지 않는다.
pub fn purpose_of(kind: Stage) -> Option<&'static str> {
    match kind {
        Stage::Problem => Some(
            "문제인식 단계입니다. 사람이 지금 겪는 불편한 점을 정리합니다. 누가 언제 어디서 무엇 때문에 불편한지 드러나게 합니다.",
        ),
        Stage::Definition => Some(
            "문제정의 단계입니다. 대상과 해결 기준을 정리합니다. 누구의 문제를 풀지, 무엇이 달라지면 풀린 것으로 볼지 드러나게 합니다.",
        ),
        Stage::Prototype => Some(
            "프로토타입 단계입니다. 프로토타입에 무엇을 담을지 정리합니다. 어떤 화면이 있어야 하는지, 화면마다 무엇이 보이고 무엇을 할 수 있어야 하는지 드러나게 합니다. 프로토타입은 qara 가 따로 만드므로 HTML 이나 코드를 대화에 적지 않습니다.",
        ),
        Stage::Prd | Stage::Trd | Stage::Design => None,
    }
}

/// AI 에 보낼 글에 넣을 것.
pub struct TalkPrompt<'a> {
    pub purpose: &'static str,
    pub instance_name: &'a str,
    /// 앞 단계들의 합의. 버린 것은 없다.
    pub earlier: &'a [EarlierAgreement],
    /// 이 단계의 합의와 버린 합의.
    pub agreements: &'a StageAgreements,
    /// 이 단계의 대화 전체. 말한 순서대로다.
    pub messages: &'a [Message],
}

impl TalkPrompt<'_> {
    /// 글 하나로 엮는다.
    pub fn compose(&self) -> String {
        let said: Vec<String> = self.messages.iter().map(quote).collect();
        let sections = [
            vec![
                section("이 단계의 목적", self.purpose),
                section("지시", INSTRUCTIONS),
                section("합의 제안하기", &how_to_propose()),
                section("앱의 이름", self.instance_name),
            ],
            self.earlier_sections(),
            self.own_sections(),
            vec![section("지금까지의 대화", &said.join("\n"))],
        ];
        sections.concat().join("\n\n")
    }

    /// 앞 단계마다 거기서 합의한 것.
    fn earlier_sections(&self) -> Vec<String> {
        let stages = self.earlier.chunk_by(|one, next| one.kind == next.kind);
        let to_section = |agreements: &[EarlierAgreement]| {
            let title = format!("앞의 {} 단계에서 합의한 것", name_of(agreements[0].kind));
            section(&title, &list(agreements.iter().map(|one| &one.body)))
        };
        stages.map(to_section).collect()
    }

    /// 이 단계에서 합의한 것과 버린 것.
    fn own_sections(&self) -> Vec<String> {
        let agreed = list(self.agreements.agreed().map(|one| &one.body));
        let discarded = list(self.agreements.discarded().map(|one| &one.body));
        let warning = "사람이 하지 않기로 한 것입니다. 다시 제안하지 않습니다.";
        vec![
            section("이 단계에서 합의한 것", &agreed),
            section(
                "이 단계에서 버린 합의",
                &format!("{warning}\n\n{discarded}"),
            ),
        ]
    }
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
fn list<'a>(sentences: impl Iterator<Item = &'a String>) -> String {
    let lines: Vec<String> = sentences.map(|sentence| format!("- {sentence}")).collect();
    if lines.is_empty() {
        return "아직 없습니다.".to_owned();
    }
    lines.join("\n")
}

/// 제목을 붙인 묶음 하나.
fn section(title: &str, content: &str) -> String {
    format!("# {title}\n\n{content}")
}

/// 누가 한 말인지 표시한 말 하나.
fn quote(message: &Message) -> String {
    let speaker = match message.speaker {
        Speaker::Person => "person",
        Speaker::Ai => "ai",
    };
    format!("<{speaker}>\n{}\n</{speaker}>", message.body)
}
