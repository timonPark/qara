//! Codex 연결 부품을, CLI 를 흉내 내는 실행 파일을 상대로 본다.
use std::time::Duration;

use qara_server::ai::{AnswerPart, Failure, FailureDetail, FailureKind, SignalLimits, Stage};
use serde_json::json;
use tokio::time::timeout;

use crate::ai_ask::chunk;
use crate::cli_answers::{answer_to, ask, asking_with, with_limits};
use crate::test_cli::{CODEX, TestCli, arguments};

#[tokio::test]
async fn passes_the_answer_and_then_the_end() {
    let answer = ask(&TestCli::like(&CODEX), "질문").await;

    assert_eq!(answer, [chunk("OK\n"), AnswerPart::Done]);
}

/// 글만 받게 하는 인자. 값이 있는 것은 값과 함께 적었다.
const REQUIRED: [&[&str]; 27] = [
    &["exec", "--json"],
    &["--ephemeral"],
    &["--skip-git-repo-check"],
    &["--ignore-user-config"],
    &["--ignore-rules"],
    &["--sandbox", "read-only"],
    &["--color", "never"],
    &["--disable", "shell_tool"],
    &["--disable", "view_image"],
    &["--disable", "apps"],
    &["--disable", "plugins"],
    &["--disable", "remote_plugin"],
    &["--disable", "tool_suggest"],
    &["--disable", "hooks"],
    &["--disable", "memories"],
    &["--disable", "image_generation"],
    &["--disable", "goals"],
    &["--disable", "unbounded_connection_retries"],
    &["-c", "approval_policy=\"never\""],
    &["-c", "web_search=\"disabled\""],
    &["-c", "agents.enabled=false"],
    &["-c", "project_doc_max_bytes=0"],
    &["-c", "skills.include_instructions=false"],
    &["-c", "skills.bundled.enabled=false"],
    &["-c", "cli_auth_credentials_store=\"file\""],
    &["-c", "model_reasoning_effort=\"medium\""],
    &["-"],
];

#[tokio::test]
async fn turns_off_everything_but_answering() {
    let cli = TestCli::like(&CODEX);
    ask(&cli, "질문").await;

    let arguments = arguments(&cli.answering_run());
    for expected in REQUIRED {
        let mut parts = arguments.windows(expected.len());
        let given = parts.any(|part| part == expected);
        assert!(given, "{expected:?} 가 없다: {arguments:?}");
    }
    assert!(
        !arguments
            .iter()
            .any(|given| given == "--model" || given == "-m")
    );
}

/// 조사 5.2 의 실패 본보기처럼, 이 글로 실패했다고 알리는 줄.
fn turn_failed(message: &str) -> String {
    json!({ "type": "turn.failed", "error": { "message": message } }).to_string()
}

/// 로그인이 풀렸다는 글.
const LOGGED_OUT: [&str; 3] = [
    "Not logged in",
    "Your access token could not be refreshed",
    "unexpected status 401 Unauthorized",
];

/// 사용 한도에 걸렸다는 글.
const LIMITED: [&str; 7] = [
    "You’ve hit your usage limit. Upgrade to Pro",
    "Your workspace is out of credits",
    "You hit your spend cap",
    "Quota exceeded",
    "To use Codex with your ChatGPT plan",
    "exceeded retry limit, last status: 429",
    "rate limit exceeded",
];

/// 답이 길이 한도에 걸렸다는 글.
const TRUNCATED: &str = "Incomplete response returned, reason: max_output_tokens";

/// 보낸 글이 문맥보다 길다는 글.
const TOO_LONG: &str = "Codex ran out of room in the model's context window";

/// `turn.failed` 의 글과, 그것이 가리키는 실패.
fn named_failures() -> impl Iterator<Item = (&'static str, Failure)> {
    let logged_out = LOGGED_OUT.map(|text| (text, FailureDetail::CliLoggedOut.into()));
    let limited = LIMITED.map(|text| (text, FailureKind::RateLimited.into()));
    let others = [
        (TRUNCATED, FailureKind::Truncated.into()),
        (TOO_LONG, FailureDetail::InputTooLong.into()),
        ("something else", FailureDetail::CliFailed.into()),
    ];
    logged_out.into_iter().chain(limited).chain(others)
}

#[tokio::test]
async fn tells_the_failures_that_codex_describes() {
    for (message, failure) in named_failures() {
        let cli = TestCli::like(&CODEX);
        let answer = answer_to(&cli, &turn_failed(message), "1").await;
        assert_eq!(answer, [AnswerPart::Failed(failure)], "{message}");
    }
}

#[tokio::test]
async fn tells_the_failures_written_to_the_standard_error() {
    let too_long = "Error: turn/start: turn/start failed: Input exceeds the maximum length of \
                    1048576 characters. (code -32602), data: {}";
    for (error, detail) in [
        (
            "Error: Not logged in. Run `codex login` or set CODEX_API_KEY.",
            FailureDetail::CliLoggedOut,
        ),
        (too_long, FailureDetail::InputTooLong),
        ("Error: something else", FailureDetail::CliFailed),
    ] {
        let cli = TestCli::like(&CODEX);
        cli.set("error", error);
        let answer = answer_to(&cli, "", "1").await;
        assert_eq!(answer, [AnswerPart::Failed(detail.into())], "{error}");
    }
}

#[tokio::test]
async fn an_answer_that_is_not_surely_whole_is_a_failure() {
    let cut = CODEX.success.split(r#"{"type":"turn.completed""#).next();
    let empty = CODEX.success.replace("OK\\n", "");
    for (output, exit) in [
        (CODEX.success, "1"),
        (cut.unwrap(), "0"),
        (empty.as_str(), "0"),
        ("알 수 없는 출력\n{\"type\":7}\n", "0"),
        ("", "0"),
    ] {
        let answer = answer_to(&TestCli::like(&CODEX), output, exit).await;
        let end = answer.last().cloned();
        let failed = AnswerPart::Failed(FailureDetail::CliFailed.into());
        assert_eq!(end, Some(failed), "{output}");
    }
}

#[tokio::test]
async fn passes_what_came_before_the_answer_was_cut() {
    let before = CODEX.success.split(r#"{"type":"turn.completed""#).next();
    let failed = turn_failed(TRUNCATED);
    let output = format!("{}{failed}\n", before.unwrap());

    let answer = answer_to(&TestCli::like(&CODEX), &output, "1").await;

    let truncated = AnswerPart::Failed(FailureKind::Truncated.into());
    assert_eq!(answer, [chunk("OK\n"), truncated]);
}

#[tokio::test]
async fn reconnecting_over_and_over_is_not_a_sign_of_life() {
    let cli = TestCli::like(&CODEX);
    cli.set("answer", "{\"type\":\"turn.started\"}\n");
    cli.set("hang", "");
    let nag = r#"{"type":"error","message":"Reconnecting... 1/5"}"#;
    cli.set("nags", &format!("{nag}\n"));
    let limits = SignalLimits {
        first: Duration::from_secs(60),
        between: Duration::from_millis(500),
    };
    let asking = asking_with(&CODEX, with_limits(&cli, limits)).await;

    let asked = asking.ask(Stage::Prd, "질문");
    let answer = timeout(Duration::from_secs(5), asked).await;

    let failed = AnswerPart::Failed(FailureDetail::Timeout.into());
    assert_eq!(answer.expect("끝나지 않는다"), [failed]);
}
