//! OpenAI 의 구독 연결. 내 컴퓨터의 Codex 를 실행한다.
mod answer;
mod failure;
mod login;

use std::time::Duration;

use answer::CodexAnswer;

use super::adapter::{AdapterRequest, SignalLimits, Signals};
use super::cli::{Cli, CliSpec, Task};

/// Codex. 값의 근거는 `docs/qara-ai-connection.md` 1.2 에 있다.
pub static CODEX: CliSpec = CliSpec {
    name: "codex",
    path_variable: "QARA_CODEX_BIN",
    passed_variables: &["CODEX_HOME"],
    fixed_variables: &[],
    login_check: login::LOGIN_CHECK,
    is_logged_in: login::is_logged_in,
    // 답을 다 만들 때까지 아무 줄도 오지 않을 수 있다. 끊긴 연결은 CLI 가 300초 만에 스스로 끊는다.
    limits: SignalLimits {
        first: Duration::from_secs(120),
        between: Duration::from_secs(1_800),
    },
    ask,
};

/// 대화 화면 없이 답 하나를 받고, 명령·웹·앱·설정·기록에 닿는 기능은 모두 끄는 인자.
/// 하나하나의 뜻과 끌 수 없는 것은 `docs/qara-ai-connection.md` 1.2 의 "글만 받게 하는 방법"에 있다.
#[rustfmt::skip]
const ARGUMENTS: &[&str] = &[
    "exec", "--json", "--ephemeral", "--skip-git-repo-check", "--ignore-user-config", "--ignore-rules",
    "--sandbox", "read-only", "--color", "never",
    "--disable", "shell_tool", "--disable", "view_image", "--disable", "apps", "--disable", "plugins",
    "--disable", "remote_plugin", "--disable", "tool_suggest", "--disable", "hooks", "--disable", "memories",
    "--disable", "image_generation", "--disable", "goals",
    // 연결이 안 되면 끝없이 다시 시도하지 않게 한다.
    "--disable", "unbounded_connection_retries",
    "-c", r#"approval_policy="never""#, "-c", r#"web_search="disabled""#, "-c", "agents.enabled=false",
    "-c", "project_doc_max_bytes=0", "-c", "skills.include_instructions=false",
    "-c", "skills.bundled.enabled=false", "-c", login::FILE_LOGIN,
];

/// 요청의 글을 보내고 답을 읽는다.
fn ask(cli: &Cli, request: AdapterRequest) -> Signals {
    let effort = format!(r#"model_reasoning_effort="{}""#, request.effort());
    // `-` 는 글을 표준 입력으로 받게 한다.
    let arguments = [ARGUMENTS, &["-c", &effort, "-"]].concat();
    let task = Task::new(&arguments, request.prompt);
    cli.ask(task.in_empty_folder(), CodexAnswer::default())
}
