use std::process::ExitStatus;

use serde::Deserialize;

use super::super::adapter::Signal;
use super::super::cli::AnswerReader;
use super::super::failure::{Failure, FailureDetail};
use super::failure::described_by;

/// 끊긴 연결을 다시 잇는다는 알림의 앞부분. 연결이 안 되는 동안 되풀이된다.
const RECONNECTING: &str = "Reconnecting...";

/// `codex` 의 출력 한 줄 가운데 답을 읽는 데 쓰는 것. 모르는 줄은 넘긴다.
#[derive(Deserialize)]
#[serde(tag = "type")]
enum Line {
    /// 답이나 생각 같은 것 하나가 끝났다.
    #[serde(rename = "item.completed")]
    ItemCompleted { item: Item },
    /// 성공의 끝.
    #[serde(rename = "turn.completed")]
    TurnCompleted,
    /// 실패의 끝.
    #[serde(rename = "turn.failed")]
    TurnFailed { error: Problem },
    /// 도중의 문제. 다시 연결한다는 알림일 수도 있어 끝으로 보지 않는다.
    #[serde(rename = "error")]
    Error { message: String },
    #[serde(other)]
    Unknown,
}

/// 끝난 것 하나.
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Item {
    /// 답의 글 전체. 여러 번 오면 마지막 것이 답이다.
    AgentMessage { text: String },
    #[serde(other)]
    Unknown,
}

/// 실패의 까닭. 이름은 없고 글만 있다.
#[derive(Deserialize)]
struct Problem {
    message: String,
}

/// `codex` 의 출력에서 읽은 것. 답을 조각으로 내보내지 않으므로 모아 두었다가 끝에 한 번에 내보낸다.
#[derive(Default)]
pub struct CodexAnswer {
    answer: String,
    completed: bool,
    /// 지금까지 알려 준 실패의 원인.
    failure: Option<Failure>,
}

impl AnswerReader for CodexAnswer {
    fn read(&mut self, line: &str) -> Option<Signal> {
        match serde_json::from_str(line).unwrap_or(Line::Unknown) {
            Line::ItemCompleted {
                item: Item::AgentMessage { text },
            } => self.answer = text,
            Line::TurnCompleted => {
                self.completed = true;
                return Some(self.collected());
            }
            Line::TurnFailed { error } => {
                self.failure = described_by(&error.message).or(self.failure);
                return Some(self.collected());
            }
            Line::Error { message } if message.starts_with(RECONNECTING) => return None,
            Line::ItemCompleted { .. } | Line::Error { .. } | Line::Unknown => {}
        }
        Some(Signal::Alive)
    }

    fn read_error(&mut self, line: &str) {
        let text = line.strip_prefix("Error: ").unwrap_or(line);
        self.failure = self.failure.or(described_by(text));
    }

    fn finish(&self, status: ExitStatus) -> Signal {
        if self.completed && !self.answer.is_empty() && status.success() {
            return Signal::Done;
        }
        let unknown = FailureDetail::CliFailed.into();
        Signal::Failed(self.failure.unwrap_or(unknown))
    }
}

impl CodexAnswer {
    /// 모아 둔 답을 내보낸다. 도중에 잘렸어도 거기까지는 내보낸다.
    fn collected(&self) -> Signal {
        if self.answer.is_empty() {
            return Signal::Alive;
        }
        Signal::Chunk(self.answer.clone())
    }
}
