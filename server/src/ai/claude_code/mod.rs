//! Claude 의 구독 연결. 내 컴퓨터의 Claude Code 를 실행한다.
mod answer;
mod login;

use std::time::Duration;

use answer::ClaudeAnswer;

use super::adapter::{Adapter, AdapterRequest, SignalLimits, Signals};
use super::cli::{Cli, CliSpec};
use super::kinds::Level;

/// Claude Code. 값의 근거는 `docs/qara-ai-connection.md` 1.1 에 있다.
pub static CLAUDE_CODE: CliSpec = CliSpec {
    name: "claude",
    path_variable: "QARA_CLAUDE_BIN",
    passed_variables: &["CLAUDE_CONFIG_DIR"],
    fixed_variables: &[
        // 답의 길이 한도. 모델의 최대다.
        ("CLAUDE_CODE_MAX_OUTPUT_TOKENS", "128000"),
        // 긴 글을 CLI 가 요약해 줄이지 않게 한다.
        ("DISABLE_AUTO_COMPACT", "1"),
        ("DISABLE_AUTOUPDATER", "1"),
    ],
    login_check: login::LOGIN_CHECK,
    is_logged_in: login::is_logged_in,
};

/// 대화 화면 없이 답 하나를 받고, 파일·명령·웹·설정·기록에 닿는 기능은 모두 끄는 인자.
/// 하나하나의 뜻은 `docs/qara-ai-connection.md` 1.1 의 "글만 받게 하는 방법"에 있다.
#[rustfmt::skip]
const ARGUMENTS: &[&str] = &[
    "-p",
    "--output-format", "stream-json", "--verbose", "--include-partial-messages",
    "--tools", "", "--strict-mcp-config",
    "--restricted", "--safe-mode", "--disable-slash-commands", "--no-chrome",
    "--permission-mode", "dontAsk", "--permission-prompts", "none",
    "--no-session-persistence",
    "--system-prompt", SYSTEM_PROMPT,
];

/// 답변 수준에 맞는 인자. 근거는 `docs/qara-ai-connection.md` 4.1 에 있다.
fn effort(level: Level) -> [&'static str; 2] {
    match level {
        Level::Default => ["--effort", "medium"],
        Level::Deep => ["--effort", "high"],
    }
}

/// CLI 의 긴 기본 지시를 대신한다. 할 일은 보낸 글에 모두 있다.
const SYSTEM_PROMPT: &str = "받은 글의 부탁에 글로만 답합니다. 도구는 쓸 수 없습니다.";

/// CLI 는 끊긴 연결을 길게는 300초 만에 알아채고 스스로 다시 시도한다. 그보다 먼저 끊지 않는다.
const LIMITS: SignalLimits = SignalLimits {
    first: Duration::from_secs(120),
    between: Duration::from_secs(330),
};

/// Claude Code 연결 부품.
pub struct ClaudeCode {
    cli: Cli,
    limits: SignalLimits,
}

impl ClaudeCode {
    /// 이 CLI 를 실행하는 연결 부품.
    pub fn new(cli: Cli) -> Self {
        let limits = LIMITS;
        Self { cli, limits }
    }

    /// 한도 시간만 바꾼 연결 부품. 테스트가 몇 분을 기다리지 않게 한다.
    pub fn with_limits(self, limits: SignalLimits) -> Self {
        Self { limits, ..self }
    }
}

impl Adapter for ClaudeCode {
    fn limits(&self) -> SignalLimits {
        self.limits
    }

    fn call(&self, request: AdapterRequest) -> Signals {
        let reader = ClaudeAnswer::default();
        let arguments = [ARGUMENTS, &effort(request.level_to_send())].concat();
        self.cli.ask(arguments, request.prompt, reader)
    }
}
