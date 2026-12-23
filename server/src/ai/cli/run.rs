use std::io::{self, ErrorKind};
use std::process::ExitStatus;

use futures_util::StreamExt;
use futures_util::stream::BoxStream;
use tokio::process::Command;

use super::super::failure::FailureDetail;
use super::Cli;
use super::execution::{CliOutput, execute};

/// CLI 가 끝난 뒤의 결과.
pub struct Finished {
    pub status: ExitStatus,
    /// 표준 출력 전체.
    pub text: String,
}

impl Cli {
    /// 이 인자로 실행한다. 글은 인자가 아니라 표준 입력으로 넘긴다.
    /// 돌려준 흐름을 버리면 CLI 를 끝낸다.
    pub fn run(
        &self,
        arguments: &[&str],
        input: String,
    ) -> Result<BoxStream<'static, CliOutput>, FailureDetail> {
        let program = self.program().ok_or(FailureDetail::CliMissing)?;
        let mut command = Command::new(program);
        command.args(arguments).env_clear().envs(self.variables());
        let outputs = execute(command, input).map_err(|error| self.not_started(&error))?;
        Ok(outputs.boxed())
    }

    /// 끝까지 실행하고 결과를 모은다. 짧게 끝나는 확인에 쓴다.
    pub async fn finish(&self, arguments: &[&str]) -> Result<Finished, FailureDetail> {
        let mut outputs = self.run(arguments, String::new())?;
        let mut text = String::new();
        while let Some(output) = outputs.next().await {
            match output {
                CliOutput::Line(line) => text = text + &line + "\n",
                CliOutput::ErrorLine(_) => {}
                CliOutput::Exited(status) => return Ok(Finished { status, text }),
            }
        }
        Err(FailureDetail::CliFailed)
    }

    /// 구독으로 로그인돼 있는가. CLI 가 알려 주는 것으로만 알고, 자격 증명 파일은 열지 않는다.
    pub async fn is_logged_in(&self) -> Result<Option<bool>, FailureDetail> {
        let check = self.finish(self.spec.login_check).await?;
        Ok((self.spec.is_logged_in)(&check))
    }

    /// 실행하지 못한 원인. 실행 파일이 그사이 없어졌거나, 그것을 돌릴 프로그램이 없을 수 있다.
    fn not_started(&self, error: &io::Error) -> FailureDetail {
        eprintln!("{} 을 실행하지 못했다: {error}", self.spec.name);
        match error.kind() {
            ErrorKind::NotFound => FailureDetail::CliMissing,
            _ => FailureDetail::CliFailed,
        }
    }
}
