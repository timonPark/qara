//! 이 컴퓨터의 진짜 `codex` 와 `agy` 로 보는 테스트. 구독의 사용량이 들어 평소에는 돌지 않는다.
//! `cargo test --test api real_codex -- --ignored --nocapture`
use std::collections::BTreeSet;
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use qara_server::ai::{AnswerPart, Stage};
use tokio::time::{sleep, timeout};

use crate::cli_answers::asking_with;
use crate::real_claude::{folder_of, group_of, lines_of, on_this_computer, text_of};
use crate::test_cli::{ANTIGRAVITY, CODEX, Imitated};

/// 이 CLI 에 짧은 계산을 두 답변 수준으로 물어 답을 확인한다.
async fn assert_answers(imitated: &Imitated) {
    let asking = asking_with(imitated, on_this_computer()).await;

    // 고른 적이 없는 계정은 PRD 가 기본, TRD 가 깊게다.
    for stage in [Stage::Prd, Stage::Trd] {
        let answer = asking.ask(stage, "12 곱하기 12 는? 숫자만 답해.").await;

        println!("{} {stage:?} 에서 받은 것: {answer:?}", imitated.name);
        assert_eq!(answer.last(), Some(&AnswerPart::Done));
        let text: String = answer.iter().filter_map(text_of).collect();
        assert!(text.contains("144"), "{text}");
    }
}

/// 이 테스트가 띄운, 답하고 있는 CLI 의 프로세스 번호.
async fn answering(imitated: &Imitated) -> String {
    let parent = format!("{} ", process::id());
    let asks = format!(" {} ", imitated.asks_with);
    loop {
        let children = lines_of("ps", &["-Ao", "ppid=,pid=,command="]);
        let mut children = children.iter();
        let child = children.find(|line| line.starts_with(&parent) && line.contains(&asks));
        if let Some(child) = child {
            return child.split_whitespace().nth(1).unwrap().to_owned();
        }
        sleep(Duration::from_millis(50)).await;
    }
}

/// 켜지고 이만큼 지난, 답하는 도중에 그만 받고, 프로세스와 폴더가 남지 않는지 본다.
async fn assert_stops(imitated: &Imitated, after: Duration) {
    let asking = asking_with(imitated, on_this_computer()).await;
    let prompt = "1부터 200까지 한 줄에 하나씩 한글로 써.";
    let answer = asking.start(Stage::Prd, prompt).await;
    let receiving = tokio::spawn(answer.collect::<Vec<_>>());
    let cli = timeout(Duration::from_secs(10), answering(imitated)).await;
    let cli = cli.unwrap();
    let folder = folder_of(&cli);
    sleep(after).await;
    assert!(!group_of(&cli).is_empty(), "멈추기 전에 끝났다");

    let stopped = Instant::now();
    receiving.abort();

    wait_until_ended(&cli, &folder).await;
    let took = stopped.elapsed();
    println!("{} 을 멈춘 뒤 모두 끝나기까지 {took:?}", imitated.name);
}

/// 이 CLI 의 프로세스 묶음과 폴더가 없어질 때까지 기다린다.
async fn wait_until_ended(cli: &str, folder: &str) {
    let gone = async {
        while !group_of(cli).is_empty() || Path::new(folder).exists() {
            sleep(Duration::from_millis(50)).await;
        }
    };
    let gone = timeout(Duration::from_secs(10), gone).await;
    assert!(gone.is_ok(), "남아 있다: {:?}", group_of(cli));
}

/// `agy` 가 보낸 글과 답을 남긴 대화들.
fn conversations() -> BTreeSet<OsString> {
    let home = PathBuf::from(env::var_os("HOME").unwrap());
    let texts = fs::read_dir(home.join(".gemini/antigravity-cli/brain"));
    let texts = texts.into_iter().flatten();
    texts.map(|text| text.unwrap().file_name()).collect()
}

/// 앞서 있던 대화만 남을 때까지 기다린다.
async fn wait_until_only(before: &BTreeSet<OsString>) {
    let cleaned = async {
        while conversations() != *before {
            sleep(Duration::from_millis(100)).await;
        }
    };
    let cleaned = timeout(Duration::from_secs(10), cleaned).await;
    assert!(cleaned.is_ok(), "대화가 남아 있다");
}

#[tokio::test]
#[ignore = "진짜 codex 를 불러 구독의 사용량이 든다"]
async fn codex_answers() {
    assert_answers(&CODEX).await;
}

#[tokio::test]
#[ignore = "진짜 codex 를 불러 구독의 사용량이 든다"]
async fn stopping_ends_codex() {
    assert_stops(&CODEX, Duration::from_secs(3)).await;
}

/// 대화가 남았는지 세므로 답하기와 멈추기를 차례로 본다.
#[tokio::test]
#[ignore = "진짜 agy 를 불러 구독의 사용량이 든다"]
async fn antigravity_answers_and_stops_and_leaves_no_conversation() {
    let before = conversations();
    assert_answers(&ANTIGRAVITY).await;
    wait_until_only(&before).await;

    assert_stops(&ANTIGRAVITY, Duration::from_secs(5)).await;
    wait_until_only(&before).await;
}
