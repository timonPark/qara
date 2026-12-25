//! Antigravity CLI 연결 부품을, CLI 를 흉내 내는 실행 파일을 상대로 본다.
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use futures_util::StreamExt;
use qara_server::ai::{AnswerPart, Failure, FailureDetail, FailureKind, Stage};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::time::{sleep, timeout};

use crate::ai_ask::{Asking, chunk};
use crate::claude_code::wait_until_gone;
use crate::cli_answers::{answer_to, ask, asking_with, hanging, wait_until_no_folder};
use crate::test_cli::{ANTIGRAVITY, TestCli, arguments, recorded, server_with, variable};

#[tokio::test]
async fn passes_the_chunks_in_order_and_then_the_end() {
    let answer = ask(&TestCli::like(&ANTIGRAVITY), "질문").await;

    assert_eq!(answer, [chunk("O"), chunk("K\n"), AnswerPart::Done]);
}

#[tokio::test]
async fn sends_the_prompt_as_one_line_of_json() {
    let cli = TestCli::like(&ANTIGRAVITY);
    let prompt = "\"큰따옴표\"\n둘째 줄\r\n--model x";
    ask(&cli, prompt).await;

    let sent = recorded(&cli.answering_run(), "prompt");
    assert_eq!(sent.lines().count(), 1);
    let sent: Value = serde_json::from_str(&sent).unwrap();
    assert_eq!(
        sent,
        json!({ "event": "user", "message": { "content": prompt } })
    );
}

/// 글만 받게 하는 인자. 값이 있는 것은 값과 함께 적었다.
const REQUIRED: [&[&str]; 7] = [
    &["--no-server"],
    &["--agent", "qara-text"],
    &["--input-format", "stream-json"],
    &["--output-format", "stream-json"],
    &["--disable-slash-commands"],
    &["--effort", "medium"],
    &["--log-file"],
];

#[tokio::test]
async fn turns_off_everything_but_answering() {
    let cli = TestCli::like(&ANTIGRAVITY);
    ask(&cli, "질문").await;

    let run = cli.answering_run();
    let arguments = arguments(&run);
    for expected in REQUIRED {
        let mut parts = arguments.windows(expected.len());
        let given = parts.any(|part| part == expected);
        assert!(given, "{expected:?} 가 없다: {arguments:?}");
    }
    assert!(!arguments.iter().any(|given| given == "--model"));
    let folder = recorded(&run, "folder").trim_end().to_owned();
    assert_eq!(settings_in(&arguments), safe_settings(&folder));
}

/// 이 뒤에 오는 인자.
fn after<'a>(name: &str, arguments: &'a [String]) -> &'a str {
    let position = arguments.iter().position(|given| given == name);
    &arguments[position.unwrap() + 1]
}

/// 인자로 받은 설정.
fn settings_in(arguments: &[String]) -> Value {
    serde_json::from_str(after("--settings", arguments)).unwrap()
}

/// 조사 1.3 의 설정. 구독이 아닌 요금이 나오는 것과 폴더 밖의 파일을 읽는 것을 막는다.
fn safe_settings(folder: &str) -> Value {
    json!({
        "agentMode": "", "toolPermission": "strict", "allowNonWorkspaceAccess": false,
        "enableTerminalSandbox": true, "useG1Credits": false, "modelProvider": "",
        "disableSlashCommands": true, "trustedWorkspaces": [folder],
        "permissions": { "allow": [], "ask": [], "deny": [
            "read_file(*)", "write_file(*)", "command(*)", "read_url(*)",
            "execute_url(*)", "download_url(*)", "mcp(*)",
        ] },
    })
}

#[tokio::test]
async fn brings_only_an_agent_without_tools_into_the_folder() {
    let cli = TestCli::like(&ANTIGRAVITY);
    ask(&cli, "질문").await;

    let run = cli.answering_run();
    assert_eq!(recorded(&run, "files"), "./.agents/agents/qara-text.md\n");
    let agent = recorded(&run, "given/.agents/agents/qara-text.md");
    for line in [
        "name: qara-text",
        "mainAgent: true",
        "excludeDefaultComponents: true",
        "inheritCustomizations: false",
        "inheritMcp: false",
        "tools: []",
        "commandExecutionPolicy: off",
    ] {
        assert!(agent.lines().any(|given| given == line), "{line}");
    }
}

/// 조사 5.3 의 실패 본보기처럼, 이 글로 실패했다고 알리는 줄.
fn failed_result(error: &str) -> String {
    let result = json!({ "status": "ERROR", "response": "", "error": error, "num_turns": 1 });
    json!({ "event": "result", "result": result }).to_string() + "\n"
}

/// 사용 한도의 본보기.
const LIMITED: &str =
    "API error (attempt 3): RESOURCE_EXHAUSTED (code 429): Individual quota reached.";

#[tokio::test]
async fn tells_the_failures_in_the_result() {
    let truncated = "response exceeded the output token limit";
    let failures: [(&str, Failure); 3] = [
        (LIMITED, FailureKind::RateLimited.into()),
        (truncated, FailureKind::Truncated.into()),
        ("something else", FailureDetail::CliFailed.into()),
    ];
    for (error, failure) in failures {
        // 표준 입력으로 받은 실행은 실패해도 0 으로 끝날 수 있다.
        let cli = TestCli::like(&ANTIGRAVITY);
        let answer = answer_to(&cli, &failed_result(error), "0").await;
        assert_eq!(answer, [AnswerPart::Failed(failure)], "{error}");
    }
}

#[tokio::test]
async fn tells_the_failures_written_to_the_standard_error() {
    let limited = r#"AGY_ERROR: {"short_error":"quota","error_code":429,"code_kind":"http"}"#;
    let logged_out = "Error: authentication required. Run 'agy login' to log in, then retry.";
    let failures: [(&str, Failure); 3] = [
        (limited, FailureKind::RateLimited.into()),
        (logged_out, FailureDetail::CliLoggedOut.into()),
        ("something else", FailureDetail::CliFailed.into()),
    ];
    for (error, failure) in failures {
        let cli = TestCli::like(&ANTIGRAVITY);
        cli.set("error", error);
        let answer = answer_to(&cli, "", "3").await;
        assert_eq!(answer, [AnswerPart::Failed(failure)], "{error}");
    }
}

/// 성공 본보기의 답을 한 번 더 내보내는 줄.
const REPEATED: &str =
    r#"{"event":"step_update","step_update":{"step_type":"agent_response","text_delta":"OK\n"}}"#;

/// 성공 본보기에서 이 부분만 바꾼 출력.
fn changed(from: &str, to: &str) -> String {
    let output = ANTIGRAVITY.success.replace(from, to);
    assert_ne!(output, ANTIGRAVITY.success);
    output
}

#[tokio::test]
async fn an_answer_that_is_not_surely_whole_is_a_failure() {
    let end = ANTIGRAVITY.success.lines().last().unwrap();
    // 온전한 답에는 없고, 일찍 끝난 답에만 까닭이 적힌다.
    let stopped = r#""num_turns":1,"finished_reason":"print_timeout""#;
    for output in [
        changed(end, ""),
        // 도중에 실패해 처음부터 다시 쓴 답이다.
        changed(end, &format!("{REPEATED}\n{end}")),
        changed(r#""text_delta":"O""#, r#""other":"O""#),
        changed(r#""num_turns":1"#, stopped),
        r#"{"event":"result","result":{"status":"SUCCESS","response":""}}"#.to_owned(),
        "알 수 없는 출력\n{\"event\":7}\n".to_owned(),
        String::new(),
    ] {
        let answer = answer_to(&TestCli::like(&ANTIGRAVITY), &output, "0").await;
        let failed = AnswerPart::Failed(FailureDetail::CliFailed.into());
        assert_eq!(answer.last(), Some(&failed), "{output}");
    }
}

#[tokio::test]
async fn does_not_wait_for_a_cli_that_stays_after_the_result() {
    for (output, end) in [
        (ANTIGRAVITY.success, AnswerPart::Done),
        (
            &failed_result(LIMITED),
            AnswerPart::Failed(FailureKind::RateLimited.into()),
        ),
        (
            &failed_result("something else"),
            AnswerPart::Failed(FailureDetail::CliFailed.into()),
        ),
    ] {
        let cli = TestCli::like(&ANTIGRAVITY);
        cli.set("hang", "");

        let answer = timeout(Duration::from_secs(5), answer_to(&cli, output, "0")).await;

        assert_eq!(answer.expect("끝나지 않는다").last(), Some(&end));
        wait_until_gone(&cli.answering_run()).await;
    }
}

/// 성공 본보기의 대화 번호.
const CONVERSATION: &str = "9ec58bfd-4d67-4f5e-83a5-9d907e9c6b1f";

/// CLI 가 대화를 남기는 홈 폴더.
struct Home(TempDir);

impl Home {
    /// 이 대화의 글과, 사용자의 다른 대화의 글이 있는 홈 폴더.
    fn new() -> Self {
        let home = Self(tempfile::tempdir().unwrap());
        for conversation in [CONVERSATION, "other"] {
            fs::create_dir_all(home.text_of(conversation).join("logs")).unwrap();
        }
        home
    }

    /// 이 대화의 보낸 글과 답이 남는 폴더.
    fn text_of(&self, conversation: &str) -> PathBuf {
        let texts = self.0.path().join(".gemini/antigravity-cli/brain");
        texts.join(conversation)
    }

    /// 이 CLI 와 이 홈 폴더를 쓰는 서버로 부르게 준비한다.
    async fn asking(&self, cli: &TestCli) -> Asking {
        let home = variable("HOME", self.0.path());
        let env = cli.on_path().into_iter().chain([home]).collect();
        asking_with(&ANTIGRAVITY, server_with(env)).await
    }

    /// 이 대화만 지워질 때까지 기다린다.
    async fn wait_until_cleaned(&self, cli: &TestCli) {
        let cleaned = async {
            while self.text_of(CONVERSATION).exists() {
                sleep(Duration::from_millis(20)).await;
            }
        };
        let cleaned = timeout(Duration::from_secs(8), cleaned).await;
        assert!(cleaned.is_ok(), "대화의 글이 남아 있다");
        let runs = cli.runs_with("conversations");
        assert_eq!(runs.len(), 1);
        let expected = ["conversations", "clean", "--yes", CONVERSATION];
        assert_eq!(arguments(&runs[0]), expected);
        assert!(self.text_of("other").exists());
    }
}

#[tokio::test]
async fn leaves_no_conversation_behind() {
    let (cli, home) = (TestCli::like(&ANTIGRAVITY), Home::new());

    home.asking(&cli).await.ask(Stage::Prd, "질문").await;

    home.wait_until_cleaned(&cli).await;
}

#[tokio::test]
async fn leaves_no_conversation_behind_when_stopped_in_the_middle() {
    let (cli, home) = (hanging(&ANTIGRAVITY), Home::new());

    let asking = home.asking(&cli).await;
    let mut answer = asking.start(Stage::Prd, "질문").await;
    // 대화 번호는 답보다 앞줄에 있다. 첫 조각을 받았으면 서버가 번호도 받은 것이다.
    assert_eq!(answer.next().await, Some(chunk("O")));
    drop(answer);

    home.wait_until_cleaned(&cli).await;
}

#[tokio::test]
async fn never_erases_a_folder_that_the_id_does_not_name() {
    for id in [
        "../../..",
        "other",
        "",
        "9ec58bfd-4d67-4f5e-83a5-9d907e9c6b/f",
    ] {
        let (cli, home) = (TestCli::like(&ANTIGRAVITY), Home::new());
        let output = ANTIGRAVITY.success.replace(CONVERSATION, id);
        cli.set("answer", &output);

        home.asking(&cli).await.ask(Stage::Prd, "질문").await;
        wait_until_no_folder(&cli.answering_run()).await;
        sleep(Duration::from_millis(100)).await;

        assert!(cli.runs_with("conversations").is_empty());
        assert!(home.text_of(CONVERSATION).exists() && home.text_of("other").exists());
    }
}

#[tokio::test]
async fn finds_the_conversation_after_other_lines() {
    let (cli, home) = (TestCli::like(&ANTIGRAVITY), Home::new());
    let output = format!("새 버전이 있다\n{}", ANTIGRAVITY.success);
    cli.set("answer", &output);

    home.asking(&cli).await.ask(Stage::Prd, "질문").await;

    home.wait_until_cleaned(&cli).await;
}

#[tokio::test]
async fn erases_the_text_even_when_the_cli_cannot_clean() {
    for (problem, value) in [("clean-exit", "1"), ("clean-hang", "")] {
        let (cli, home) = (TestCli::like(&ANTIGRAVITY), Home::new());
        cli.set(problem, value);

        home.asking(&cli).await.ask(Stage::Prd, "질문").await;

        home.wait_until_cleaned(&cli).await;
    }
}

#[tokio::test]
async fn the_last_reason_on_stderr_is_the_failure() {
    let cli = TestCli::like(&ANTIGRAVITY);
    cli.set(
        "error",
        "RESOURCE_EXHAUSTED\nError: authentication required\n",
    );

    let answer = answer_to(&cli, "", "1").await;

    let failed = AnswerPart::Failed(FailureDetail::CliLoggedOut.into());
    assert_eq!(answer, [failed]);
}
