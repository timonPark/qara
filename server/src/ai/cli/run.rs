use std::io::{self, ErrorKind};
use std::path::Path;
use std::process::ExitStatus;

use futures_util::StreamExt;
use futures_util::stream::BoxStream;
use tokio::process::Command;

use super::super::failure::FailureDetail;
use super::Cli;
use super::execution::{CliOutput, execute};
use super::task::{Prepare, Task};

/// CLI 가 끝난 뒤의 결과.
pub struct Finished {
    pub status: ExitStatus,
    /// 표준 출력 전체.
    pub text: String,
    /// 표준 오류 전체. 계정의 정보가 있을 수 있어 로그에 남기지 않는다.
    pub errors: String,
}

impl Finished {
    /// 이렇게 끝난 결과.
    fn new(status: ExitStatus, text: String, errors: String) -> Self {
        Self {
            status,
            text,
            errors,
        }
    }
}

impl Cli {
    /// 빈 임시 폴더에서 이 일을 시킨다. 돌려준 흐름을 버리면 CLI 를 끝낸다.
    pub fn run(
        &self,
        prepare: impl Prepare,
    ) -> Result<BoxStream<'static, CliOutput>, FailureDetail> {
        let program = self.program().ok_or(FailureDetail::CliMissing)?;
        self.start(&program, prepare)
            .map_err(|error| self.not_started(&error))
    }

    /// 이 실행 파일을 켠다.
    fn start(
        &self,
        program: &Path,
        prepare: impl Prepare,
    ) -> io::Result<BoxStream<'static, CliOutput>> {
        let folder = tempfile::Builder::new().prefix("qara-").tempdir()?;
        let task = prepare(folder.path())?;
        let mut command = Command::new(program);
        let command = command.args(&task.arguments);
        command.env_clear().envs(self.variables());
        Ok(execute(command, folder, task)?.boxed())
    }

    /// 끝까지 실행하고 결과를 모은다. 짧게 끝나는 확인에 쓴다.
    pub async fn finish(&self, arguments: &[&str]) -> Result<Finished, FailureDetail> {
        let task = Task::new(arguments, String::new());
        let mut outputs = self.run(task.in_empty_folder())?;
        let (mut text, mut errors) = (String::new(), String::new());
        while let Some(output) = outputs.next().await {
            match output {
                CliOutput::Line(line) => text = text + &line + "\n",
                CliOutput::ErrorLine(line) => errors = errors + &line + "\n",
                CliOutput::Exited(status) => return Ok(Finished::new(status, text, errors)),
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
