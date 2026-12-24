use std::process::ExitStatus;

use serde::Deserialize;

use super::super::adapter::Signal;
use super::super::cli::AnswerReader;
use super::super::failure::{Failure, FailureDetail, FailureKind};

/// 보낸 글이 모델이 받는 길이를 넘었을 때의 글귀. 이 실패에는 이름이 따로 없다.
const TOO_LONG: &str = "Prompt is too long";

/// `claude` 의 출력 한 줄 가운데 답을 읽는 데 쓰는 것. 모르는 줄은 넘긴다.
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Line {
    /// AI 가 보낸 이벤트.
    StreamEvent { event: Event },
    /// 블록 하나의 전체 글. 조각과 겹치므로 글은 읽지 않는다. 실패했으면 원인의 이름이 있다.
    Assistant { error: Option<String> },
    /// 끝. 성공과 실패 모두 이 줄로 온다.
    Result(ResultLine),
    #[serde(other)]
    Unknown,
}

/// AI 가 보낸 이벤트 하나.
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Event {
    MessageStart,
    /// 메시지가 끝날 때 멈춘 까닭을 알린다.
    MessageDelta {
        delta: Stop,
    },
    ContentBlockDelta {
        delta: Delta,
    },
    #[serde(other)]
    Unknown,
}

/// 메시지 하나가 멈춘 까닭.
#[derive(Deserialize)]
struct Stop {
    stop_reason: Option<String>,
}

/// 블록에 더해진 것. 생각한 글 같은 다른 것은 답이 아니다.
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Delta {
    TextDelta {
        text: String,
    },
    #[serde(other)]
    Unknown,
}

/// 끝을 알리는 줄. 실패해도 `subtype` 은 `success` 이므로 `is_error` 로 본다.
#[derive(Deserialize)]
struct ResultLine {
    is_error: bool,
    /// 답의 전체 글이나 오류의 글.
    result: Option<String>,
    /// AI 가 답을 멈춘 까닭.
    stop_reason: Option<String>,
}

/// `claude` 의 출력에서 읽은 것.
#[derive(Default)]
pub struct ClaudeAnswer {
    /// 지금까지 내보낸 답.
    answer: String,
    /// 앞의 메시지가 멈춘 까닭.
    stopped: Option<String>,
    /// 마지막으로 온, 실패 원인의 이름.
    error: Option<String>,
    result: Option<ResultLine>,
}

impl AnswerReader for ClaudeAnswer {
    fn read(&mut self, line: &str) -> Option<Signal> {
        match serde_json::from_str(line).unwrap_or(Line::Unknown) {
            Line::StreamEvent { event } => return Some(self.read_event(event)),
            Line::Assistant { error: Some(error) } => self.error = Some(error),
            Line::Result(result) => self.result = Some(result),
            Line::Assistant { error: None } | Line::Unknown => {}
        }
        Some(Signal::Alive)
    }

    fn finish(&self, status: ExitStatus) -> Signal {
        let result = self.result.as_ref().filter(|result| !result.is_error);
        let Some(result) = result else {
            return Signal::Failed(self.named_failure());
        };
        match result.stop_reason.as_deref() {
            Some(reason) if is_length_limit(reason) => {
                Signal::Failed(FailureKind::Truncated.into())
            }
            Some("refusal") => Signal::Failed(FailureDetail::CliFailed.into()),
            _ if status.success() && self.is_whole(result) => Signal::Done,
            _ => Signal::Failed(FailureDetail::CliFailed.into()),
        }
    }
}

impl ClaudeAnswer {
    /// AI 가 보낸 이벤트에서 답의 조각을 찾는다.
    fn read_event(&mut self, event: Event) -> Signal {
        match event {
            Event::MessageStart if !self.answer.is_empty() => {
                return Signal::Failed(self.started_over());
            }
            Event::MessageDelta { delta } => self.stopped = delta.stop_reason,
            Event::ContentBlockDelta {
                delta: Delta::TextDelta { text },
            } => {
                self.answer.push_str(&text);
                return Signal::Chunk(text);
            }
            Event::MessageStart | Event::ContentBlockDelta { .. } | Event::Unknown => {}
        }
        Signal::Alive
    }

    /// 내보낸 조각이 빠짐없는가. 끝을 알리는 줄에는 답의 전체 글이 있다.
    fn is_whole(&self, result: &ResultLine) -> bool {
        let last = result.result.as_deref().unwrap_or_default();
        !self.answer.is_empty() && self.answer.trim_end().ends_with(last.trim())
    }

    /// CLI 가 요청을 다시 보냈다. 이미 내보낸 조각 뒤에 답이 처음부터 다시 올 수 있어 온전하지 않다.
    fn started_over(&self) -> Failure {
        match self.stopped.as_deref() {
            Some(reason) if is_length_limit(reason) => FailureKind::Truncated.into(),
            _ => FailureDetail::CliFailed.into(),
        }
    }

    /// CLI 가 알린 실패의 원인. 어느 이름이 무엇인지는 `docs/qara-ai-connection.md` 6.1 에 있다.
    fn named_failure(&self) -> Failure {
        match self.error.as_deref() {
            Some("authentication_failed" | "oauth_org_not_allowed") => {
                FailureDetail::CliLoggedOut.into()
            }
            Some("rate_limit" | "billing_error") => FailureKind::RateLimited.into(),
            Some("max_output_tokens") => FailureKind::Truncated.into(),
            _ if self.says(TOO_LONG) => FailureDetail::InputTooLong.into(),
            _ => FailureDetail::CliFailed.into(),
        }
    }

    /// 끝을 알리는 줄의 글에 이 글귀가 있는가.
    fn says(&self, phrase: &str) -> bool {
        let text = self.result.as_ref().and_then(|line| line.result.as_ref());
        text.is_some_and(|text| text.contains(phrase))
    }
}

/// 답이 길이 한도에 걸려 멈췄다는 까닭인가.
fn is_length_limit(reason: &str) -> bool {
    matches!(reason, "max_tokens" | "model_context_window_exceeded")
}
