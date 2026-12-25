//! Codex 와 Antigravity CLI 의 연결 부품이 함께 지킬 것을, CLI 를 흉내 내는 실행 파일을 상대로 본다.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use qara_server::ai::{
    Adapter, AiOptions, AnswerPart, Cli, CliAdapter, FailureDetail, ServerEnv, SignalLimits, Stage,
};
use serde_json::Value;
use tokio::time::{sleep, timeout};

use crate::ai_ask::Asking;
use crate::ai_connections::API_KEY;
use crate::claude_code::{KEPT_BACK, SERVER_FOLDER, variables_of, wait_until_gone};
use crate::test_cli::{
    ANTIGRAVITY, CLAUDE, CODEX, Imitated, TestCli, arguments, recorded, server_with, variable,
};

/// 이 CLI 의 AI 를 구독으로 쓰는 계정으로 부르게 준비한다. 키와 모델 이름도 저장돼 있다.
pub async fn asking_with(imitated: &Imitated, options: AiOptions) -> Asking {
    let asking = Asking::with(options).await;
    asking.subscribe_to(imitated.provider).await;
    asking
}

/// 이 CLI 를 `PATH` 에서 찾는 서버로 이 글을 보내고, 받은 것을 모두 모은다.
pub async fn ask(cli: &TestCli, prompt: &str) -> Vec<AnswerPart> {
    let asking = asking_with(cli.imitated, server_with(cli.on_path())).await;
    asking.ask(Stage::Prd, prompt).await
}

/// 이렇게 출력하고 이 종료 코드로 끝나는 CLI 의 답.
pub async fn answer_to(cli: &TestCli, output: &str, exit: &str) -> Vec<AnswerPart> {
    cli.set("answer", output);
    cli.set("answer-exit", exit);
    ask(cli, "질문").await
}

/// 이 CLI 를 이 한도 시간으로 부르는 서버의 설정.
pub fn with_limits(cli: &TestCli, limits: SignalLimits) -> AiOptions {
    let options = server_with(cli.on_path());
    let program = Cli::new(cli.imitated.spec, &ServerEnv::new(cli.on_path()));
    let adapter = CliAdapter::new(program).with_limits(limits);
    AiOptions {
        connections: options.connections.with_adapter(&(Arc::new(adapter) as _)),
        ..options
    }
}

/// 두 CLI 모두.
const BOTH: [&Imitated; 2] = [&CODEX, &ANTIGRAVITY];

#[test]
fn waits_as_long_as_the_research_found() {
    for (imitated, between) in [(&CODEX, 1_800), (&ANTIGRAVITY, 300)] {
        let program = Cli::new(imitated.spec, &ServerEnv::default());
        let limits = CliAdapter::new(program).limits();

        assert_eq!(limits.first, Duration::from_secs(120));
        assert_eq!(limits.between, Duration::from_secs(between));
    }
}

#[tokio::test]
async fn says_when_the_cli_is_missing_or_logged_out() {
    for imitated in BOTH {
        let cli = TestCli::like(imitated);
        cli.set("login", imitated.logged_out);
        cli.set("login-exit", "1");
        assert_eq!(ask(&cli, "질문").await, failed(FailureDetail::CliLoggedOut));
        assert!(cli.answering_runs().is_empty());

        cli.uninstall();
        assert_eq!(ask(&cli, "질문").await, failed(FailureDetail::CliMissing));
    }
}

/// 이 원인의 실패 하나뿐인 답.
fn failed(detail: FailureDetail) -> Vec<AnswerPart> {
    vec![AnswerPart::Failed(detail.into())]
}

#[tokio::test]
async fn an_unsuccessful_exit_without_a_known_reason_is_a_failure() {
    for imitated in BOTH {
        let answer = answer_to(&TestCli::like(imitated), "모르는 출력\n", "2").await;
        assert_eq!(answer, failed(FailureDetail::CliFailed));
    }
}

/// 이 실행이 표준 입력으로 받은 글.
fn prompt_of(cli: &TestCli, run: &Path) -> String {
    let input = recorded(run, "prompt");
    if cli.imitated.name != ANTIGRAVITY.name {
        return input;
    }
    let message: Value = serde_json::from_str(&input).unwrap();
    message["message"]["content"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn passes_the_prompt_exactly_and_never_as_an_argument() {
    let long = "가나다라마바사아자차".repeat(10_000);
    let prompts = [
        long.as_str(),
        "\"큰따옴표\" '작은따옴표'\n둘째 줄\r\n\n",
        "--model gpt\n-c a=b",
        "; touch hacked; $(touch hacked) `touch hacked` | cat && $HOME",
    ];
    for (imitated, prompt) in BOTH.iter().flat_map(|cli| prompts.map(|text| (cli, text))) {
        let cli = TestCli::like(imitated);
        ask(&cli, prompt).await;

        let run = cli.answering_run();
        assert!(prompt_of(&cli, &run) == prompt, "{}", imitated.name);
        let part: String = prompt.chars().take(10).collect();
        assert!(!arguments(&run).iter().any(|given| given.contains(&part)));
    }
}

#[tokio::test]
async fn runs_in_its_own_folder_that_is_gone_afterwards_and_knows_nothing_else() {
    let repository = Path::new(SERVER_FOLDER).parent().unwrap().to_str().unwrap();
    for imitated in BOTH {
        let cli = TestCli::like(imitated);
        ask(&cli, "질문").await;

        let run = cli.answering_run();
        for name in ["args", "env", "folder"] {
            let given = recorded(&run, name);
            for secret in [repository, API_KEY, "my-model"] {
                assert!(!given.contains(secret), "{name} 에 {secret} 이 있다");
            }
        }
        wait_until_no_folder(&run).await;
    }
}

/// 이 단계를 부를 때 CLI 가 받은 인자. 실행마다 다른 폴더의 경로는 지운다.
async fn arguments_for(imitated: &'static Imitated, stage: Stage) -> Vec<String> {
    let cli = TestCli::like(imitated);
    let asking = asking_with(imitated, server_with(cli.on_path())).await;
    asking.ask(stage, "질문").await;
    let run = cli.answering_run();
    let folder = recorded(&run, "folder");
    let given = arguments(&run).into_iter();
    given
        .map(|given| given.replace(folder.trim_end(), ""))
        .collect()
}

#[tokio::test]
async fn a_deeper_level_changes_only_the_effort() {
    for imitated in BOTH {
        // 고른 적이 없는 계정은 PRD 가 기본, TRD 가 깊게다. 문제인식에는 답변 수준이 없다.
        let default = arguments_for(imitated, Stage::Prd).await;
        let deep = arguments_for(imitated, Stage::Trd).await;

        let changed: Vec<_> = default.iter().zip(&deep).filter(|(a, b)| a != b).collect();
        let [(medium, high)] = changed[..] else {
            panic!("{} 에서 바뀐 것: {changed:?}", imitated.name);
        };
        assert_eq!(&medium.replace("medium", "high"), high);
        assert_eq!(default.len(), deep.len());
        assert_eq!(arguments_for(imitated, Stage::Problem).await, default);
    }
}

/// 실행한 폴더가 지워질 때까지 기다린다.
pub async fn wait_until_no_folder(run: &Path) {
    let folder = PathBuf::from(recorded(run, "folder").trim_end());
    let gone = async {
        while folder.exists() {
            sleep(Duration::from_millis(20)).await;
        }
    };
    let gone = timeout(Duration::from_secs(4), gone).await;
    assert!(gone.is_ok(), "폴더가 남아 있다");
}

/// 두 CLI 에 넘기는 서버의 변수. `PATH` 도 넘긴다.
const PASSED: [&str; 5] = ["HOME", "USER", "LANG", "LC_ALL", "TMPDIR"];

/// 한 CLI 에만 넘기는 변수와, qara 가 값을 정해 넣는 변수.
const OWN: [(&Imitated, &str, &[&str]); 2] = [
    (&CODEX, "CODEX_HOME", &[]),
    (
        &ANTIGRAVITY,
        "DBUS_SESSION_BUS_ADDRESS",
        &["AGY_CLI_DISABLE_AUTO_UPDATE=true"],
    ),
];

/// 서버의 환경에 있어도 넘기지 않는, 두 회사의 변수.
const KEYS: [&str; 6] = [
    "CODEX_API_KEY",
    "CODEX_ACCESS_TOKEN",
    "GEMINI_API_KEY",
    "GOOGLE_API_KEY",
    "AGY_ADC_AUTH",
    "QARA_CODEX_BIN_OTHER",
];

#[tokio::test]
async fn passes_only_the_allowed_variables() {
    for (imitated, own, fixed) in OWN {
        let cli = TestCli::like(imitated);
        let folder = tempfile::tempdir().unwrap();
        let value = folder.path().to_str().unwrap();
        let others = OWN.map(|(_, own, _)| own);
        let on_server = PASSED.iter().chain(&KEPT_BACK).chain(&KEYS).chain(&others);
        let on_server = on_server.map(|name| variable(name, value));
        let env: Vec<_> = cli.on_path().into_iter().chain(on_server).collect();
        let path = format!("PATH={}", env[0].1.to_str().unwrap());

        let asking = asking_with(imitated, server_with(env)).await;
        asking.ask(Stage::Prd, "질문").await;

        let passed = PASSED.iter().chain([&own]);
        let passed = passed.map(|name| format!("{name}={value}"));
        let fixed = fixed.iter().map(|&line| line.to_owned());
        let expected: BTreeSet<_> = passed.chain(fixed).chain([path]).collect();
        assert_eq!(variables_of(&cli.answering_run()), expected);
    }
}

/// 답을 시작했지만 끝을 알리지 않은 채 끝나지 않는 CLI.
pub fn hanging(imitated: &'static Imitated) -> TestCli {
    let cli = TestCli::like(imitated);
    let (before, _) = imitated.success.trim_end().rsplit_once('\n').unwrap();
    cli.set("answer", &format!("{before}\n"));
    cli.set("hang", "");
    cli
}

/// CLI 가 자식 프로세스까지 띄웠을 때, 답을 받던 쪽이 그만 받는다.
/// CLI 의 출력은 아직 받지 못했을 수 있다. `codex` 는 도중에 조각을 내보내지 않아 조각으로 때를 맞출 수 없다.
async fn stop_in_the_middle(cli: &TestCli, asking: &Asking) {
    let answer = asking.start(Stage::Prd, "질문").await;
    let receiving = tokio::spawn(answer.collect::<Vec<_>>());
    let started = async {
        while !cli
            .answering_runs()
            .iter()
            .any(|run| run.join("child").exists())
        {
            sleep(Duration::from_millis(20)).await;
        }
    };
    timeout(Duration::from_secs(4), started).await.unwrap();
    receiving.abort();
}

#[tokio::test]
async fn stopping_ends_the_cli_and_its_children() {
    for imitated in BOTH {
        let cli = hanging(imitated);
        let asking = asking_with(imitated, server_with(cli.on_path())).await;

        stop_in_the_middle(&cli, &asking).await;

        wait_until_gone(&cli.answering_run()).await;
    }
}

#[tokio::test]
async fn a_silent_cli_times_out_and_is_ended() {
    let (long, short) = (Duration::from_secs(60), Duration::from_millis(500));
    for (imitated, first) in BOTH.iter().flat_map(|cli| [(*cli, short), (*cli, long)]) {
        let cli = hanging(imitated);
        if first == short {
            cli.set("answer", "");
        }
        let between = if first == short { long } else { short };
        let limits = SignalLimits { first, between };
        let asking = asking_with(imitated, with_limits(&cli, limits)).await;

        let asked = asking.ask(Stage::Prd, "질문");
        let answer = timeout(Duration::from_secs(5), asked).await.unwrap();

        let end = AnswerPart::Failed(FailureDetail::Timeout.into());
        assert_eq!(answer.last(), Some(&end), "{}", imitated.name);
        wait_until_gone(&cli.answering_run()).await;
    }
}

#[tokio::test]
async fn an_ai_without_a_saved_connection_runs_its_own_cli_only() {
    for imitated in BOTH {
        let all = [&CLAUDE, &CODEX, &ANTIGRAVITY].map(TestCli::like);
        let paths = all
            .iter()
            .map(|cli| variable(cli.imitated.path_variable, cli.program()));
        let env = all[0].on_path().into_iter().chain(paths).collect();
        let asking = asking_with(imitated, server_with(env)).await;
        let forget = "DELETE FROM ai_connections WHERE account_id = $1";
        asking.change_db(forget).await;

        let answer = asking.ask(Stage::Prd, "질문").await;

        assert_eq!(answer.last(), Some(&AnswerPart::Done));
        for cli in &all {
            let asked = cli.imitated.name == imitated.name;
            assert_eq!(cli.answering_runs().len(), usize::from(asked));
        }
    }
}
