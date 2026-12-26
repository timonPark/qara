use super::sentence::Sentence;

/// 줄 첫머리에 있으면 그 줄이 제안이라는 표기. AI 에게 이렇게 적으라고 부탁한다.
pub const PROPOSAL_MARK: &str = "[제안]";

/// AI 의 답을 말과 제안으로 나눈 것.
pub struct Heard {
    /// 제안을 뺀 나머지 말.
    pub body: String,
    /// 제안의 문장들. 위에서부터이고, 첫 것이 1번이다.
    pub proposals: Vec<Sentence>,
}

impl Heard {
    /// AI 가 답한 그대로의 글에서 제안을 골라낸다. 저장된 말은 바뀌지 않으므로 번호도 늘 같다.
    pub fn from_answer(answer: &str) -> Self {
        let lines = || answer.lines().map(|line| (line, proposal_in(line)));
        let rest = lines().filter(|(_, proposal)| proposal.is_none());
        let rest: Vec<&str> = rest.map(|(line, _)| line).collect();
        Self {
            body: without_marks(&rest.join("\n")).trim().to_owned(),
            proposals: lines().filter_map(|(_, proposal)| proposal).collect(),
        }
    }
}

/// 이 줄이 제안이면 그 문장.
fn proposal_in(line: &str) -> Option<Sentence> {
    let text = line.trim_start().strip_prefix(PROPOSAL_MARK)?;
    Sentence::new(&without_marks(text)).ok()
}

/// 표기를 뺀 글. 표기를 잘못 쓴 답에서도 기호는 화면에 보이지 않게 한다.
fn without_marks(text: &str) -> String {
    let with_space = format!("{PROPOSAL_MARK} ");
    text.replace(&with_space, "").replace(PROPOSAL_MARK, "")
}
