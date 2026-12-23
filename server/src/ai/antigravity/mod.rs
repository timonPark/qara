//! Gemini 의 구독 연결. 내 컴퓨터의 Antigravity CLI 를 실행한다.
mod answer;
mod conversation;
mod failure;
mod login;
mod task;

use std::path::Path;
use std::time::Duration;

use answer::AntigravityAnswer;

use super::adapter::{AdapterRequest, SignalLimits, Signals};
use super::cli::{Cli, CliSpec};

/// Antigravity CLI. 값의 근거는 `docs/qara-ai-connection.md` 1.3 에 있다.
pub static ANTIGRAVITY: CliSpec = CliSpec {
    name: "agy",
    path_variable: "QARA_AGY_BIN",
    // Linux 에서 로그인을 찾는 데 쓴다.
    passed_variables: &["DBUS_SESSION_BUS_ADDRESS"],
    fixed_variables: &[("AGY_CLI_DISABLE_AUTO_UPDATE", "true")],
    login_check: login::LOGIN_CHECK,
    is_logged_in: login::is_logged_in,
    // CLI 가 분당 한도를 만나면 4분까지 스스로 기다렸다 다시 한다.
    limits: SignalLimits {
        first: Duration::from_secs(120),
        between: Duration::from_secs(300),
    },
    ask,
};

/// 요청의 글을 보내고 답을 읽는다.
fn ask(cli: &Cli, request: AdapterRequest) -> Signals {
    let own = cli.clone();
    let prepare = move |folder: &Path| {
        let task = task::answering(folder, &request.prompt)?;
        Ok(task.with_cleanup(conversation::cleanup(own)))
    };
    cli.ask(prepare, AntigravityAnswer::default())
}
