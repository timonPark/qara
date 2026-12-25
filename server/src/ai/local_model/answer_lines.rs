use futures_util::stream::{self, StreamExt};
use reqwest::Response;
use serde::Deserialize;

use super::super::adapter::{Signal, Signals};
use super::super::failure::{FailureDetail, FailureKind};

/// 답의 한 줄. 모르는 칸은 넘긴다.
#[derive(Deserialize)]
struct AnswerLine {
    #[serde(default)]
    message: Message,
    #[serde(default)]
    done: bool,
    /// 끝난 이유.
    #[serde(default)]
    done_reason: String,
    /// 답하는 도중에 난 오류. 이때도 상태 코드는 200 이다.
    error: Option<String>,
}

impl AnswerLine {
    /// 이 줄이 알리는 끝.
    fn end(&self) -> Option<Signal> {
        let is_cut = self.done_reason == "length";
        let end = if is_cut {
            Signal::Failed(FailureKind::Truncated.into())
        } else {
            Signal::Done
        };
        self.done.then_some(end)
    }
}

/// 줄에 든 말. 생각한 글(`thinking`)은 답이 아니므로 읽지 않는다.
#[derive(Default, Deserialize)]
struct Message {
    #[serde(default)]
    content: String,
}

/// 한 줄에 JSON 하나씩 오는 답을 신호로 바꾼다. 흐름을 버리면 요청도 끊긴다.
pub fn read_answer(response: Response) -> Signals {
    let lines = Lines {
        response,
        unread: Vec::new(),
    };
    let signals = stream::unfold(Some(lines), async |lines| {
        let mut lines = lines?;
        let signals = match lines.next().await {
            Some(line) => signals_in(&line),
            None => vec![Signal::Failed(FailureDetail::ProviderError.into())],
        };
        let ended = signals.iter().any(is_end);
        Some((stream::iter(signals), (!ended).then_some(lines)))
    });
    signals.flatten().boxed()
}

/// 이 신호로 답이 끝나는가.
fn is_end(signal: &Signal) -> bool {
    matches!(signal, Signal::Done | Signal::Failed(_))
}

/// 한 줄에 든 신호들. 끝을 알리는 줄에 답의 조각이 함께 있을 수 있다.
fn signals_in(line: &[u8]) -> Vec<Signal> {
    let line = serde_json::from_slice::<AnswerLine>(line).ok();
    let Some(line) = line.filter(|line| line.error.is_none()) else {
        return vec![Signal::Failed(FailureDetail::ProviderError.into())];
    };
    let end = line.end();
    let content = line.message.content;
    let first = if content.is_empty() {
        Signal::Alive
    } else {
        Signal::Chunk(content)
    };
    [Some(first), end].into_iter().flatten().collect()
}

/// 응답의 본문을 줄마다 끊어 읽는다.
struct Lines {
    response: Response,
    /// 받았지만 아직 줄로 내보내지 않은 것.
    unread: Vec<u8>,
}

impl Lines {
    /// 다음 줄. 본문이 끝났거나 도중에 끊겼으면 없다.
    async fn next(&mut self) -> Option<Vec<u8>> {
        loop {
            if let Some(end) = self.unread.iter().position(|byte| *byte == b'\n') {
                return Some(self.unread.drain(..=end).collect());
            }
            let bytes = self.response.chunk().await.ok()??;
            self.unread.extend_from_slice(&bytes);
        }
    }
}
