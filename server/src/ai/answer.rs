use std::time::Duration;

use futures_util::stream::{self, BoxStream, StreamExt};
use tokio::time::error::Elapsed;
use tokio::time::timeout;

use super::adapter::{Signal, SignalLimits, Signals};
use super::failure::{Failure, FailureDetail, FailureKind};

/// AI 호출이 돌려주는 답. `Done` 이나 `Failed` 하나로 끝난다. 버리면 호출이 멈춘다.
pub type Answer = BoxStream<'static, AnswerPart>;

/// 답의 흐름에 있는 것 하나.
#[derive(Clone, Debug, PartialEq)]
pub enum AnswerPart {
    /// 답의 조각.
    Chunk(String),
    /// 답이 온전히 끝났다. 이것을 받기 전의 조각들을 온전한 답으로 다루지 않는다.
    Done,
    /// 실패로 끝났다. 앞서 조각이 있었어도 온전한 답이 아니다.
    Failed(Failure),
}

/// 연결 부품이 다음 신호를 보내기를 기다리는 중.
struct Waiting {
    signals: Signals,
    /// 이번 신호의 한도 시간.
    limit: Duration,
    /// 첫 신호 뒤의 한도 시간.
    between: Duration,
}

/// 연결 부품의 신호를 답으로 바꾼다. 한도 시간을 넘기면 연결 부품을 멈추고 실패로 끝낸다.
pub fn answer_from(signals: Signals, limits: SignalLimits) -> Answer {
    let waiting = Waiting {
        signals,
        limit: limits.first,
        between: limits.between,
    };
    let answer = stream::unfold(Some(waiting), async |waiting| {
        let mut waiting = waiting?;
        let part = waiting.next_part().await;
        let goes_on = matches!(part, AnswerPart::Chunk(_));
        Some((part, goes_on.then_some(waiting)))
    });
    answer.boxed()
}

/// 부르기 전에 끝난 답.
pub fn failed_answer(failure: Failure) -> Answer {
    stream::iter([AnswerPart::Failed(failure)]).boxed()
}

impl Waiting {
    /// 답에 드러나는 다음 신호. 살아 있다는 표시는 시간만 다시 재고 넘어간다.
    async fn next_signal(&mut self) -> Result<Option<Signal>, Elapsed> {
        loop {
            let signal = timeout(self.limit, self.signals.next()).await?;
            self.limit = self.between;
            if !matches!(signal, Some(Signal::Alive)) {
                return Ok(signal);
            }
        }
    }

    /// 다음에 돌려줄 것.
    async fn next_part(&mut self) -> AnswerPart {
        match self.next_signal().await {
            Err(_) => AnswerPart::Failed(FailureDetail::Timeout.into()),
            // 연결 부품이 끝을 알리지 않고 끝났다. 온전한 답인지 알 수 없다.
            Ok(None | Some(Signal::Alive)) => AnswerPart::Failed(FailureKind::Other.into()),
            Ok(Some(Signal::Chunk(text))) => AnswerPart::Chunk(text),
            Ok(Some(Signal::Done)) => AnswerPart::Done,
            Ok(Some(Signal::Failed(failure))) => AnswerPart::Failed(failure),
        }
    }
}
