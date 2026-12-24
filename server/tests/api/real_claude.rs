//! 이 컴퓨터의 진짜 `claude` 로 보는 테스트. 구독의 사용량이 들어 평소에는 돌지 않는다.
//! `cargo test --test api real_claude -- --ignored --nocapture`
use std::path::Path;
use std::process::{self, Command};
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use qara_server::ai::{AiOptions, AnswerPart, ConnectionList, ServerEnv, Stage};
use tokio::time::{sleep, timeout};

use crate::ai_connections::with_secret_key;
use crate::claude_code::asking_with;

/// 이 컴퓨터에 설치된 CLI 를 쓰는 서버의 설정.
pub fn on_this_computer() -> AiOptions {
    AiOptions {
        connections: ConnectionList::on_server(&ServerEnv::of_this_process()),
        ..with_secret_key(b'a')
    }
}

/// 이 명령의 출력을 줄마다 나눈 것.
pub fn lines_of(program: &str, arguments: &[&str]) -> Vec<String> {
    let output = Command::new(program).args(arguments).output().unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    text.lines().map(|line| line.trim().to_owned()).collect()
}

/// 이 테스트가 띄운, 답하고 있는 `claude` 의 프로세스 번호.
fn answering_claude() -> String {
    let parent = process::id().to_string();
    let children = lines_of("ps", &["-Ao", "ppid=,pid=,command="]);
    let child = children.iter().find(|line| {
        line.starts_with(&format!("{parent} ")) && line.contains(" -p --output-format ")
    });
    let child = child.expect("답하고 있는 claude 가 없다");
    child.split_whitespace().nth(1).unwrap().to_owned()
}

/// 이 프로세스의 작업 폴더.
pub fn folder_of(process: &str) -> String {
    let fields = lines_of("lsof", &["-a", "-p", process, "-d", "cwd", "-Fn"]);
    let folder = fields.iter().find_map(|field| field.strip_prefix('n'));
    folder.unwrap().to_owned()
}

/// 이 프로세스가 이끄는 묶음에 남아 있는 프로세스들.
pub fn group_of(leader: &str) -> Vec<String> {
    let all = lines_of("ps", &["-Ao", "pgid=,pid=,command="]);
    let in_group = |line: &String| line.starts_with(&format!("{leader} "));
    all.into_iter().filter(in_group).collect()
}

#[tokio::test]
#[ignore = "진짜 claude 를 불러 구독의 사용량이 든다"]
async fn answers_at_each_level() {
    let asking = asking_with(on_this_computer()).await;

    // 고른 적이 없는 계정은 PRD 가 기본, TRD 가 깊게다.
    for stage in [Stage::Prd, Stage::Trd] {
        let answer = asking.ask(stage, "12 곱하기 12 는? 숫자만 답해.").await;

        println!("{stage:?} 에서 받은 것: {answer:?}");
        assert_eq!(answer.last(), Some(&AnswerPart::Done));
        let text: String = answer.iter().filter_map(text_of).collect();
        assert!(text.contains("144"), "{text}");
    }
}

/// 조각의 글.
pub fn text_of(part: &AnswerPart) -> Option<&str> {
    match part {
        AnswerPart::Chunk(text) => Some(text),
        _ => None,
    }
}

#[tokio::test]
#[ignore = "진짜 claude 를 불러 구독의 사용량이 든다"]
async fn stopping_in_the_middle_ends_the_cli() {
    let asking = asking_with(on_this_computer()).await;
    let prompt = "1부터 200까지 한 줄에 하나씩 한글로 써.";
    let mut answer = asking.start(Stage::Prd, prompt).await;
    assert!(matches!(answer.next().await, Some(AnswerPart::Chunk(_))));
    let claude = answering_claude();
    let folder = folder_of(&claude);
    println!("멈추기 전: {:?}, 폴더 {folder}", group_of(&claude).len());

    let stopped = Instant::now();
    drop(answer);

    let gone = async {
        while !group_of(&claude).is_empty() || Path::new(&folder).exists() {
            sleep(Duration::from_millis(50)).await;
        }
    };
    let gone = timeout(Duration::from_secs(10), gone).await;
    assert!(gone.is_ok(), "남아 있다: {:?}", group_of(&claude));
    println!("멈춘 뒤 모두 끝나기까지 {:?}", stopped.elapsed());
}
