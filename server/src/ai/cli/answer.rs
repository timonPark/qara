use std::future::ready;
use std::process::ExitStatus;

use futures_util::StreamExt;
use futures_util::stream::{self, BoxStream};

use super::super::adapter::{Signal, Signals};
use super::super::failure::FailureDetail;
use super::Cli;
use super::execution::CliOutput;
use super::task::Prepare;

/// CLI 하나의 출력에서 답을 읽는 방법.
pub trait AnswerReader: Send + 'static {
    /// 표준 출력의 한 줄. 답의 조각이 아니면 `Signal::Alive` 다. 끝이나 실패를 돌려주면 CLI 를 멈춘다.
    /// 살아 있다는 표시로도 세지 않을 줄이면 `None` 이다. 한도 시간이 다시 시작되지 않는다.
    fn read(&mut self, line: &str) -> Option<Signal>;

    /// 표준 오류의 한 줄. 실패의 원인을 여기에만 적는 CLI 가 읽는다. 로그에 남기지 않는다.
    fn read_error(&mut self, _line: &str) {}

    /// CLI 가 끝났다. 온전한 답이었는지 판단한다.
    fn finish(&self, status: ExitStatus) -> Signal;
}

impl Cli {
    /// 이 일을 시켜 답을 흘려보낸다. 로그인돼 있지 않으면 시키지 않는다.
    pub fn ask(&self, prepare: impl Prepare, reader: impl AnswerReader) -> Signals {
        let cli = self.clone();
        let answer = async move {
            let outputs = cli.run_logged_in(prepare).await;
            outputs.map_or_else(failed, |outputs| signals_from(outputs, reader))
        };
        stream::once(answer).flatten().boxed()
    }

    /// 구독으로 로그인돼 있을 때만 실행한다. 다른 로그인이면 API 요금이 나올 수 있다.
    async fn run_logged_in(
        &self,
        prepare: impl Prepare,
    ) -> Result<BoxStream<'static, CliOutput>, FailureDetail> {
        match self.is_logged_in().await? {
            Some(true) => self.run(prepare),
            Some(false) => Err(FailureDetail::CliLoggedOut),
            None => Err(FailureDetail::CliFailed),
        }
    }
}

/// 실행하기 전에 끝난 답.
fn failed(detail: FailureDetail) -> Signals {
    stream::iter([Signal::Failed(detail.into())]).boxed()
}

/// CLI 의 출력을 읽어 신호로 바꾼다. 조각이 아닌 출력도 살아 있다는 신호다.
fn signals_from(outputs: BoxStream<'static, CliOutput>, mut reader: impl AnswerReader) -> Signals {
    let mut signal_of = move |output| match output {
        CliOutput::Line(line) => reader.read(&line),
        CliOutput::ErrorLine(line) => {
            reader.read_error(&line);
            Some(Signal::Alive)
        }
        CliOutput::Exited(status) => Some(reader.finish(status)),
    };
    let signals = outputs.filter_map(move |output| ready(signal_of(output)));
    signals.boxed()
}
