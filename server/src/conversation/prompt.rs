use super::messages::{Message, Speaker};
use crate::ai::Stage;

/// 어느 단계에서나 AI 에게 하는 부탁. 물을 질문의 내용과 순서는 정하지 않는다.
const INSTRUCTIONS: &str = "\
- 앱을 만들려는 사람과 대화하며 그 사람의 생각을 함께 정리합니다.
- 앞에서 들은 말을 짧게 받아 준 뒤, 이 단계의 목적에 아직 모자란 것을 한 번에 하나만 묻습니다.
- 이미 들은 것을 다시 묻지 않고, 사람이 말하지 않은 사실을 지어내지 않습니다.
- 이 단계의 목적을 벗어나 화면, 기능, 기술을 먼저 제안하지 않습니다.
- 한국어로 서너 문장 안에서 답합니다. 화면이 글자를 그대로 보여 주므로 마크다운이나 HTML 로 꾸미지 않습니다.
- 파일을 읽거나 도구를 쓰지 않습니다. 대화에 이어질 AI 의 다음 말만 적고, 누가 한 말인지 나타내는 표시는 적지 않습니다.";

/// AI 와 말로만 대화하는 단계의 목적. 다른 단계는 말을 받지 않는다.
pub fn purpose_of(kind: Stage) -> Option<&'static str> {
    match kind {
        Stage::Problem => Some(
            "문제인식 단계입니다. 사람이 지금 겪는 불편한 점을 정리합니다. 누가 언제 어디서 무엇 때문에 불편한지 드러나게 합니다.",
        ),
        Stage::Definition => Some(
            "문제정의 단계입니다. 대상과 해결 기준을 정리합니다. 누구의 문제를 풀지, 무엇이 달라지면 풀린 것으로 볼지 드러나게 합니다.",
        ),
        Stage::Prototype | Stage::Prd | Stage::Trd | Stage::Design => None,
    }
}

/// AI 에 보낼 글에 넣을 것.
pub struct TalkPrompt<'a> {
    pub purpose: &'static str,
    pub instance_name: &'a str,
    /// 이 단계의 대화 전체. 말한 순서대로다.
    pub messages: &'a [Message],
}

impl TalkPrompt<'_> {
    /// 글 하나로 엮는다.
    pub fn compose(&self) -> String {
        let said: Vec<String> = self.messages.iter().map(quote).collect();
        [
            section("이 단계의 목적", self.purpose),
            section("지시", INSTRUCTIONS),
            section("앱의 이름", self.instance_name),
            section("지금까지의 대화", &said.join("\n")),
        ]
        .join("\n\n")
    }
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
