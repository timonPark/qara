//! Claude Code 연결 부품을, CLI 를 흉내 내는 실행 파일을 상대로 본다.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use qara_server::ai::{
    Adapter, AiOptions, AnswerPart, CLAUDE_CODE, Cli, CliAdapter, ConnectionList, Failure,
    FailureDetail, FailureKind, ListedConnection, Method, Provider, ServerEnv, SignalLimits, Stage,
};
use serde_json::{Value, json};
use tokio::time::{sleep, timeout};

use crate::ai_ask::{Asking, chunk};
use crate::ai_connections::{API_KEY, with_secret_key};
use crate::ai_settings::listed;
use crate::test_cli::{LOGGED_OUT, SUCCESS, TestCli, arguments, recorded, server_with, variable};

/// 키와 모델 이름을 저장해 둔 채 구독으로 바꾼 계정으로 부르게 준비한다.
pub async fn asking_with(options: AiOptions) -> Asking {
    let asking = Asking::with(options).await;
    let change = "UPDATE ai_connections SET method = 'subscription' WHERE account_id = $1";
    asking.change_db(change).await;
    asking
}

/// 이 CLI 를 `PATH` 에서 찾는 서버로 이 글을 보내고, 받은 것을 모두 모은다.
async fn ask(cli: &TestCli, prompt: &str) -> Vec<AnswerPart> {
    let asking = asking_with(server_with(cli.on_path())).await;
    asking.ask(Stage::Prd, prompt).await
}

#[tokio::test]
async fn passes_the_chunks_in_order_and_then_the_end() {
    let answer = ask(&TestCli::new(), "질문").await;

    assert_eq!(answer, [chunk("O"), chunk("K\n"), AnswerPart::Done]);
}

/// 답 하나만 받게 하는 인자. 값이 있는 것은 값과 함께 적었다.
const REQUIRED: [&[&str]; 13] = [
    &["--output-format", "stream-json", "--verbose"],
    &["--include-partial-messages"],
    &["--tools", ""],
    &["--strict-mcp-config"],
    &["--restricted"],
    &["--safe-mode"],
    &["--disable-slash-commands"],
    &["--no-chrome"],
    &["--permission-mode", "dontAsk"],
    &["--permission-prompts", "none"],
    &["--no-session-persistence"],
    &["--system-prompt"],
    &["--effort", "medium"],
];

#[tokio::test]
async fn turns_off_everything_but_answering() {
    let cli = TestCli::new();
    ask(&cli, "질문").await;

    let arguments = arguments(&cli.answering_run());
    let given = |expected: &[&str]| {
        arguments
            .windows(expected.len())
            .any(|part| part == expected)
    };
    for expected in REQUIRED {
        assert!(given(expected), "{expected:?} 가 없다: {arguments:?}");
    }
    assert!(!given(&["--model"]) && !given(&["--mcp-config"]));
}

/// 이 단계를 부를 때 CLI 가 받은 인자.
async fn arguments_for(stage: Stage) -> Vec<String> {
    let cli = TestCli::new();
    let asking = asking_with(server_with(cli.on_path())).await;
    asking.ask(stage, "질문").await;
    arguments(&cli.answering_run())
}

#[tokio::test]
async fn a_deeper_level_changes_only_the_effort() {
    // 고른 적이 없는 계정은 PRD 가 기본, TRD 가 깊게다. 문제인식에는 답변 수준이 없다.
    let default = arguments_for(Stage::Prd).await;
    let deep = arguments_for(Stage::Trd).await;

    let changed: Vec<_> = default.iter().zip(&deep).filter(|(a, b)| a != b).collect();
    assert_eq!(changed, [(&"medium".to_owned(), &"high".to_owned())]);
    assert_eq!(default.len(), deep.len());
    assert_eq!(arguments_for(Stage::Problem).await, default);
}

/// 서버를 켠 폴더. 저장소 안에 있다.
pub const SERVER_FOLDER: &str = env!("CARGO_MANIFEST_DIR");

#[tokio::test]
async fn runs_in_an_empty_folder_that_is_gone_afterwards() {
    let cli = TestCli::new();
    ask(&cli, "질문").await;

    let run = cli.answering_run();
    let folder = PathBuf::from(recorded(&run, "folder").trim_end());
    assert!(!folder.starts_with(Path::new(SERVER_FOLDER).parent().unwrap()));
    assert_eq!(recorded(&run, "files"), "");
    assert!(!folder.exists());
}

/// 서버의 환경에서 CLI 에 넘기는 변수. `PATH` 도 넘긴다.
const PASSED: [&str; 6] = [
    "HOME",
    "USER",
    "LANG",
    "LC_ALL",
    "TMPDIR",
    "CLAUDE_CONFIG_DIR",
];

/// 서버의 환경에 있어도 넘기지 않는 변수.
pub const KEPT_BACK: [&str; 11] = [
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_BASE_URL",
    "ANTHROPIC_MODEL",
    "CLAUDE_CODE_OAUTH_TOKEN",
    "CLAUDE_CODE_USE_BEDROCK",
    "OPENAI_API_KEY",
    "QARA_SECRET_KEY",
    "DATABASE_URL",
    "MAIL_APP_PASSWORD",
    "NOT_ON_THE_LIST",
];

/// 이 실행이 받은 환경 변수. 셸이 스스로 더하는 것은 뺀다.
pub fn variables_of(run: &Path) -> BTreeSet<String> {
    let by_shell = ["PWD=", "OLDPWD=", "SHLVL=", "_="];
    let all = recorded(run, "env");
    let given = all
        .lines()
        .filter(|line| !by_shell.iter().any(|name| line.starts_with(name)));
    given.map(str::to_owned).collect()
}

#[tokio::test]
async fn passes_only_the_allowed_variables() {
    let cli = TestCli::new();
    let on_server = PASSED.iter().chain(&KEPT_BACK);
    let on_server = on_server.map(|name| variable(name, "/value"));
    let env: Vec<_> = cli.on_path().into_iter().chain(on_server).collect();
    let path = env[0].1.to_str().unwrap().to_owned();
    let asking = asking_with(server_with(env)).await;

    asking.ask(Stage::Prd, "질문").await;

    let set_by_qara = [
        "CLAUDE_CODE_MAX_OUTPUT_TOKENS=128000",
        "DISABLE_AUTO_COMPACT=1",
        "DISABLE_AUTOUPDATER=1",
    ];
    let passed = PASSED.map(|name| format!("{name}=/value"));
    let expected = passed.into_iter().chain(set_by_qara.map(str::to_owned));
    let expected = expected.chain([format!("PATH={path}")]);
    assert_eq!(variables_of(&cli.answering_run()), expected.collect());
}

#[tokio::test]
async fn tells_the_cli_nothing_about_the_server_or_the_saved_connection() {
    let cli = TestCli::new();
    ask(&cli, "질문").await;

    let run = cli.answering_run();
    let repository = Path::new(SERVER_FOLDER).parent().unwrap().to_str().unwrap();
    for name in ["args", "env", "folder"] {
        let given = recorded(&run, name);
        for secret in [repository, API_KEY, "my-model"] {
            assert!(!given.contains(secret), "{name} 에 {secret} 이 있다");
        }
    }
}

#[tokio::test]
async fn passes_the_prompt_exactly_and_never_as_an_argument() {
    let long = "가나다라마바사아자차".repeat(10_000);
    for prompt in [
        long.as_str(),
        "\"큰따옴표\" '작은따옴표'\n둘째 줄\r\n\n",
        "--model opus\n-p",
        "; touch hacked; $(touch hacked) `touch hacked` | cat && $HOME",
    ] {
        let cli = TestCli::new();
        ask(&cli, prompt).await;

        let run = cli.answering_run();
        assert!(recorded(&run, "prompt") == prompt);
        let part: String = prompt.chars().take(10).collect();
        assert!(!arguments(&run).iter().any(|given| given.contains(&part)));
    }
}

/// 이 원인으로 끝난 것.
fn failed(failure: impl Into<Failure>) -> AnswerPart {
    AnswerPart::Failed(failure.into())
}

#[tokio::test]
async fn says_when_the_cli_is_missing() {
    let cli = TestCli::new();
    cli.uninstall();

    let answer = ask(&cli, "질문").await;

    assert_eq!(answer, [failed(FailureDetail::CliMissing)]);
}

#[tokio::test]
async fn sends_nothing_when_the_subscription_is_not_logged_in() {
    let api_login = r#"{"loggedIn":true,"authMethod":"api_key"}"#;
    for (login, exit, detail) in [
        (LOGGED_OUT, "1", FailureDetail::CliLoggedOut),
        (api_login, "0", FailureDetail::CliLoggedOut),
        ("알 수 없는 출력", "0", FailureDetail::CliFailed),
    ] {
        let cli = TestCli::new();
        cli.set("login", login);
        cli.set("login-exit", exit);

        assert_eq!(ask(&cli, "질문").await, [failed(detail)]);
        assert!(cli.answering_runs().is_empty());
    }
}

/// 조사 5.1 의 실패 본보기처럼, 이 이름과 글로 실패한 출력.
fn failure_output(error: &str, text: &str) -> String {
    let content = json!([{ "type": "text", "text": text }]);
    let message = json!({ "role": "assistant", "content": content });
    let assistant = json!({ "type": "assistant", "message": message, "error": error });
    let result = json!({
        "type": "result", "subtype": "success", "is_error": true, "result": text,
    });
    format!("{assistant}\n{result}\n")
}

/// 이렇게 출력하고 이 종료 코드로 끝나는 CLI 의 답.
async fn answer_to(output: &str, exit: &str) -> Vec<AnswerPart> {
    let cli = TestCli::new();
    cli.set("answer", output);
    cli.set("answer-exit", exit);
    ask(&cli, "질문").await
}

/// Claude Code 가 붙이는 이름과, 그것이 가리키는 실패.
fn named_failures() -> [(&'static str, Failure); 6] {
    let logged_out = FailureDetail::CliLoggedOut.into();
    let limited = FailureKind::RateLimited.into();
    [
        ("authentication_failed", logged_out),
        ("oauth_org_not_allowed", logged_out),
        ("rate_limit", limited),
        ("billing_error", limited),
        ("max_output_tokens", FailureKind::Truncated.into()),
        ("server_error", FailureDetail::CliFailed.into()),
    ]
}

#[tokio::test]
async fn tells_the_failures_that_claude_code_names() {
    for (error, failure) in named_failures() {
        let answer = answer_to(&failure_output(error, "API Error"), "1").await;
        assert_eq!(answer, [AnswerPart::Failed(failure)], "{error}");
    }
}

#[tokio::test]
async fn tells_that_the_prompt_is_too_long() {
    let output = failure_output("invalid_request", "Prompt is too long");

    let answer = answer_to(&output, "1").await;

    assert_eq!(answer, [failed(FailureDetail::InputTooLong)]);
}

#[tokio::test]
async fn an_answer_that_stopped_at_the_length_limit_is_truncated() {
    for reason in ["max_tokens", "model_context_window_exceeded"] {
        let answer = answer_to(&SUCCESS.replace("end_turn", reason), "0").await;

        let truncated = failed(FailureKind::Truncated);
        assert_eq!(answer, [chunk("O"), chunk("K\n"), truncated], "{reason}");
    }
}

#[tokio::test]
async fn an_answer_that_is_not_surely_whole_is_a_failure() {
    let cut = SUCCESS.split(r#"{"type":"result""#).next().unwrap();
    let last = r#"{"type":"result","is_error":false,"result":"","stop_reason":"end_turn"}"#;
    let refused = SUCCESS.replace("end_turn", "refusal");
    let missing_chunk = SUCCESS.replace(r#""text":"O""#, r#""other":"O""#);
    for (output, exit) in [
        (SUCCESS, "1"),
        (cut, "0"),
        (refused.as_str(), "0"),
        (missing_chunk.as_str(), "0"),
        (last, "0"),
        ("알 수 없는 출력\n{\"type\":7}\n", "0"),
        ("", "0"),
    ] {
        let answer = answer_to(output, exit).await;
        let end = answer.last().cloned();
        assert_eq!(end, Some(failed(FailureDetail::CliFailed)), "{output}");
    }
}

/// 답하던 메시지가 이 까닭으로 끝나고, CLI 가 요청을 다시 보내 새 메시지가 시작된 출력.
fn restarted_after(reason: &str) -> String {
    let event = |event: Value| json!({ "type": "stream_event", "event": event }).to_string();
    let delta = json!({ "type": "message_delta", "delta": { "stop_reason": reason } });
    let start = json!({ "type": "message_start", "message": {} });
    let (before, after) = SUCCESS.split_once("{\"type\":\"assistant\"").unwrap();
    let again = [event(delta), event(start)].join("\n");
    format!("{before}{again}\n{{\"type\":\"assistant\"{after}")
}

#[tokio::test]
async fn an_answer_that_starts_over_is_not_whole() {
    for (reason, failure) in [
        ("end_turn", failed(FailureDetail::CliFailed)),
        ("max_tokens", failed(FailureKind::Truncated)),
    ] {
        let answer = answer_to(&restarted_after(reason), "0").await;
        assert_eq!(answer, [chunk("O"), chunk("K\n"), failure], "{reason}");
    }

    // 답을 시작하기 전에 다시 보낸 것은 괜찮다.
    let start = "{\"type\":\"stream_event\",\"event\":{\"type\":\"message_start\",\"message\":{}}}";
    let answer = answer_to(&format!("{start}\n{SUCCESS}"), "0").await;
    assert_eq!(answer.last(), Some(&AnswerPart::Done));
}

/// 답을 내보낸 뒤 끝나지 않는 CLI. 끝을 알리는 줄은 아직 내보내지 않았다.
pub fn hanging_cli() -> TestCli {
    let cli = TestCli::new();
    cli.set(
        "answer",
        SUCCESS.split("{\"type\":\"assistant\"").next().unwrap(),
    );
    cli.set("hang", "");
    cli
}

/// CLI 와 그 자식 프로세스가 모두 끝나고 임시 폴더가 지워질 때까지 기다린다.
pub async fn wait_until_gone(run: &Path) {
    let folder = PathBuf::from(recorded(run, "folder").trim_end());
    let own = run.file_name().unwrap().to_str().unwrap().to_owned();
    let child = recorded(run, "child").trim_end().to_owned();
    let gone = async {
        while is_running(&own) || is_running(&child) || folder.exists() {
            sleep(Duration::from_millis(20)).await;
        }
    };
    let gone = timeout(Duration::from_secs(4), gone).await;
    assert!(gone.is_ok(), "프로세스나 폴더가 남아 있다");
}

/// 이 번호의 프로세스가 아직 있는가.
fn is_running(process: &str) -> bool {
    let kill = Command::new("kill").args(["-0", process]).output();
    kill.unwrap().status.success()
}

#[tokio::test]
async fn stopping_ends_the_cli_and_its_children() {
    let cli = hanging_cli();
    let asking = asking_with(server_with(cli.on_path())).await;
    let mut answer = asking.start(Stage::Prd, "질문").await;
    assert_eq!(answer.next().await, Some(chunk("O")));
    assert_eq!(answer.next().await, Some(chunk("K\n")));
    let run = cli.answering_run();
    assert!(is_running(recorded(&run, "child").trim_end()));

    drop(answer);

    wait_until_gone(&run).await;
}

/// 이 CLI 를 이 한도 시간으로 부르는 연결 부품만 있는 서버의 설정.
fn with_limits(cli: &TestCli, first: Duration, between: Duration) -> AiOptions {
    let program = Cli::new(&CLAUDE_CODE, &ServerEnv::new(cli.on_path()));
    let adapter = CliAdapter::new(program).with_limits(SignalLimits { first, between });
    let line = ListedConnection {
        adapter: Some(Arc::new(adapter)),
        ..listed(Provider::Claude, Method::Subscription)
    };
    AiOptions {
        connections: ConnectionList::new(vec![line]),
        ..with_secret_key(b'a')
    }
}

#[tokio::test]
async fn a_silent_cli_times_out_and_is_ended() {
    let (long, short) = (Duration::from_secs(60), Duration::from_millis(500));
    let silent = hanging_cli();
    silent.set("answer", "");
    for (cli, first, between, before) in [
        (silent, short, long, vec![]),
        (hanging_cli(), long, short, vec![chunk("O"), chunk("K\n")]),
    ] {
        let asking = asking_with(with_limits(&cli, first, between)).await;

        let asked = asking.ask(Stage::Prd, "질문");
        let answer = timeout(Duration::from_secs(5), asked).await.unwrap();

        let end = vec![failed(FailureDetail::Timeout)];
        assert_eq!(answer, [before, end].concat());
        wait_until_gone(&cli.answering_run()).await;
    }
}

#[test]
fn waits_as_long_as_the_research_found() {
    let program = Cli::new(&CLAUDE_CODE, &ServerEnv::default());

    let limits = CliAdapter::new(program).limits();

    assert_eq!(limits.first, Duration::from_secs(120));
    assert_eq!(limits.between, Duration::from_secs(330));
}

#[tokio::test]
async fn ends_a_cli_that_does_not_listen() {
    let cli = hanging_cli();
    cli.set("stubborn", "");
    let asking = asking_with(server_with(cli.on_path())).await;
    let mut answer = asking.start(Stage::Prd, "질문").await;
    answer.next().await;
    let run = cli.answering_run();

    drop(answer);

    // 스스로 끝날 시간 5초를 준 뒤에 강제로 끝낸다.
    sleep(Duration::from_secs(4)).await;
    assert!(is_running(run.file_name().unwrap().to_str().unwrap()));
    wait_until_gone(&run).await;
}

#[tokio::test]
async fn ends_the_children_that_a_finished_cli_left() {
    let cli = TestCli::new();
    cli.set("leaves-child", "");

    let answer = timeout(Duration::from_secs(5), ask(&cli, "질문")).await;

    assert_eq!(answer.unwrap().last(), Some(&AnswerPart::Done));
    wait_until_gone(&cli.answering_run()).await;
}
