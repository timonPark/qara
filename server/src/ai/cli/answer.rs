use std::process::ExitStatus;

use futures_util::StreamExt;
use futures_util::stream::{self, BoxStream};

use super::super::adapter::{Signal, Signals};
use super::super::failure::FailureDetail;
use super::Cli;
use super::execution::CliOutput;

/// CLI 하나의 출력에서 답을 읽는 방법.
pub trait AnswerReader: Send + 'static {
    /// 표준 출력의 한 줄. 답의 조각이 아니면 `Signal::Alive` 다. 끝이나 실패를 돌려주면 CLI 를 멈춘다.
    fn read(&mut self, line: &str) -> Signal;

    /// CLI 가 끝났다. 온전한 답이었는지 판단한다.
    fn finish(&self, status: ExitStatus) -> Signal;
}

impl Cli {
    /// 이 인자로 실행해 글을 보내고, 답을 흘려보낸다. 로그인돼 있지 않으면 보내지 않는다.
    pub fn ask(
        &self,
        arguments: &'static [&'static str],
        prompt: String,
        reader: impl AnswerReader,
    ) -> Signals {
        let cli = self.clone();
        let answer = async move {
            let outputs = cli.run_logged_in(arguments, prompt).await;
            outputs.map_or_else(failed, |outputs| signals_from(outputs, reader))
        };
        stream::once(answer).flatten().boxed()
    }

    /// 구독으로 로그인돼 있을 때만 실행한다. 다른 로그인이면 API 요금이 나올 수 있다.
    async fn run_logged_in(
        &self,
        arguments: &[&str],
        prompt: String,
    ) -> Result<BoxStream<'static, CliOutput>, FailureDetail> {
        match self.is_logged_in().await? {
            Some(true) => self.run(arguments, prompt),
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
    let signals = outputs.map(move |output| match output {
        CliOutput::Line(line) => reader.read(&line),
        CliOutput::ErrorLine(_) => Signal::Alive,
        CliOutput::Exited(status) => reader.finish(status),
    });
    signals.boxed()
}
