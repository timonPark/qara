use std::process::ExitStatus;

use serde::Deserialize;

use super::super::adapter::Signal;
use super::super::cli::AnswerReader;
use super::super::failure::{Failure, FailureDetail};
use super::failure::described_by;

/// `agy` 의 출력 한 줄 가운데 답을 읽는 데 쓰는 것. 모르는 줄은 넘긴다.
#[derive(Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
enum Line {
    /// 하는 일의 진행.
    StepUpdate { step_update: Step },
    /// 끝. 성공과 실패 모두 이 줄로 온다.
    Result { result: ResultLine },
    #[serde(other)]
    Unknown,
}

/// 진행 하나.
#[derive(Deserialize)]
#[serde(tag = "step_type", rename_all = "snake_case")]
enum Step {
    /// 답을 쓰는 중이다. 조각이 없을 때도 있다.
    AgentResponse { text_delta: Option<String> },
    #[serde(other)]
    Unknown,
}

/// 끝을 알리는 줄.
#[derive(Deserialize)]
struct ResultLine {
    status: String,
    /// 답의 전체 글.
    response: Option<String>,
    /// 답이 일찍 끝난 까닭. 온전한 답에는 없다.
    finished_reason: Option<String>,
    /// 실패의 까닭. 이름은 없고 글만 있다.
    error: Option<String>,
}

/// `agy` 의 출력에서 읽은 것.
#[derive(Default)]
pub struct AntigravityAnswer {
    /// 지금까지 내보낸 답.
    answer: String,
    /// 알려 준 실패의 원인.
    failure: Option<Failure>,
}

impl AnswerReader for AntigravityAnswer {
    fn read(&mut self, line: &str) -> Option<Signal> {
        match serde_json::from_str(line).unwrap_or(Line::Unknown) {
            Line::StepUpdate {
                step_update:
                    Step::AgentResponse {
                        text_delta: Some(text),
                    },
            } => {
                self.answer.push_str(&text);
                Some(Signal::Chunk(text))
            }
            Line::Result { result } => Some(self.read_result(&result)),
            Line::StepUpdate { .. } | Line::Unknown => Some(Signal::Alive),
        }
    }

    fn read_error(&mut self, line: &str) {
        // 스스로 다시 해 보는 동안의 원인이 먼저 올 수 있어, 마지막 것을 쓴다.
        self.failure = described_by(line).or(self.failure);
    }

    fn finish(&self, _: ExitStatus) -> Signal {
        self.failed_by(None)
    }
}

impl AntigravityAnswer {
    /// 이 원인의 실패. 없으면 표준 오류가 알려 준 원인, 그것도 없으면 알 수 없는 실패다.
    fn failed_by(&self, named: Option<Failure>) -> Signal {
        let unknown = FailureDetail::CliFailed.into();
        Signal::Failed(named.or(self.failure).unwrap_or(unknown))
    }

    /// 내보낸 조각이 전체 글과 같은, 끝까지 간 답인가. 도중에 처음부터 다시 쓴 답은 다르다.
    /// 종료 코드는 실패해도 0 일 수 있어 보지 않는다.
    fn is_whole(&self, result: &ResultLine) -> bool {
        let whole = result.response.as_deref().unwrap_or_default().trim();
        let ended = result.status == "SUCCESS" && result.finished_reason.is_none();
        ended && !whole.is_empty() && self.answer.trim() == whole
    }

    /// 끝을 알리는 줄을 읽는다. 답을 낸 뒤 CLI 가 끝나지 않는 일이 있어, 끝나기를 기다리지 않는다.
    fn read_result(&self, result: &ResultLine) -> Signal {
        if self.is_whole(result) {
            return Signal::Done;
        }
        let named = result.error.as_deref().and_then(described_by);
        self.failed_by(named)
    }
}
