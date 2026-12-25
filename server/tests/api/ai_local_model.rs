use std::time::Duration;

use futures_util::StreamExt;
use qara_server::ai::{
    Adapter, AiOptions, AnswerPart, ConnectionList, FailureDetail, FailureKind, ListedConnection,
    LocalModel, Method, Provider, SignalLimits, Stage,
};
use reqwest::Method as Http;
use serde_json::json;
use tokio::time::{sleep, timeout};

use crate::ai_ask::{Asking, chunks};
use crate::ai_connections::with_secret_key;
use crate::ai_settings::listed;
use crate::ollama::{Ollama, Replies, Reply, end, line, model_info};

/// 이 주소와 모델 이름을 저장하고 로컬 모델을 고른 계정. Claude 의 키도 저장돼 있다.
async fn asking_with(options: AiOptions, base_url: &str, model: &str) -> Asking {
    let asking = Asking::with(options).await;
    let connection = json!({ "method": "local", "base_url": base_url, "model": model });
    let saved = asking.account.save_local(connection).await;
    assert_eq!(saved.status(), 204);
    let choice = json!({ "provider": "local" });
    let chosen = asking.account.send(Http::PUT, "/ai/settings", choice).await;
    assert_eq!(chosen.status(), 204);
    asking
}

/// 실제 연결 목록으로 이 서버의 `gemma4` 를 부르게 준비한다.
async fn asking(ollama: &Ollama) -> Asking {
    asking_with(with_secret_key(b'a'), &ollama.url, "gemma4").await
}

/// `/api/chat` 만 이렇게 답하는 서버.
async fn chatting(chat: Reply) -> Ollama {
    Ollama::start(Replies {
        chat,
        ..Replies::default()
    })
    .await
}

/// `/api/show` 만 이렇게 답하는 서버.
async fn showing(show: Reply) -> Ollama {
    Ollama::start(Replies {
        show,
        ..Replies::default()
    })
    .await
}

/// 오류로 답하는 응답.
fn error(status: u16, message: &str) -> Reply {
    Reply {
        status,
        ..Reply::json(&json!({ "error": message }))
    }
}

/// 이 세부 원인의 실패 하나뿐인 답.
fn only_failed(detail: FailureDetail) -> Vec<AnswerPart> {
    vec![AnswerPart::Failed(detail.into())]
}

#[tokio::test]
async fn passes_the_chunks_in_order_and_then_the_end() {
    let lines = [line("하나"), line("둘"), line("셋"), end("stop")];
    let ollama = chatting(Reply::new(200, &lines.concat())).await;

    let answer = asking(&ollama).await.ask(Stage::Prd, "질문").await;

    let expected = [chunks(&["하나", "둘", "셋"]), vec![AnswerPart::Done]].concat();
    assert_eq!(answer, expected);
}

#[tokio::test]
async fn sends_the_request_the_research_decided() {
    let ollama = Ollama::start(Replies::default()).await;

    asking(&ollama).await.ask(Stage::Prd, "질문").await;

    let expected = json!({
        "model": "gemma4",
        "messages": [{ "role": "user", "content": "질문" }],
        "stream": true,
        "truncate": false,
        "shift": false,
        "options": { "num_ctx": 32_768 },
    });
    assert_eq!(ollama.chat_body(), expected);
}

#[tokio::test]
async fn asks_for_a_context_that_fits_the_prompt_and_the_model() {
    let half = 16_384;
    for (prompt, max_context, expected) in [
        ("a".repeat(half * 3), 131_072, 32_768),
        ("a".repeat(half * 3 + 1), 131_072, 65_536),
        ("가".repeat(half + 1), 131_072, 65_536),
        ("a".repeat(half * 3 + 1), 40_960, 40_960),
        ("a".to_owned(), 8_192, 8_192),
    ] {
        let show = Reply::json(&model_info(max_context, &["completion"]));
        let ollama = showing(show).await;

        asking(&ollama).await.ask(Stage::Prd, &prompt).await;

        assert_eq!(ollama.chat_body()["options"]["num_ctx"], expected);
    }
}

#[tokio::test]
async fn an_address_with_and_without_a_slash_at_the_end_is_the_same() {
    let ollama = Ollama::start(Replies::default()).await;
    for end in ["", "/", "//"] {
        let base_url = format!(" {}{end} ", ollama.url);
        let asking = asking_with(with_secret_key(b'a'), &base_url, "gemma4").await;

        let answer = asking.ask(Stage::Prd, "질문").await;

        assert_eq!(answer.last(), Some(&AnswerPart::Done));
    }
}

#[tokio::test]
async fn turns_thinking_off_only_for_a_model_that_can_think() {
    let show = Reply::json(&model_info(131_072, &["completion", "thinking"]));
    let ollama = showing(show).await;

    asking(&ollama).await.ask(Stage::Prd, "질문").await;

    assert_eq!(ollama.chat_body()["think"], false);
}

#[tokio::test]
async fn a_cut_answer_ends_as_truncated_after_its_chunks() {
    let ollama = chatting(Reply::new(200, &[line("하나"), end("length")].concat())).await;

    let answer = asking(&ollama).await.ask(Stage::Prd, "질문").await;

    let cut = AnswerPart::Failed(FailureKind::Truncated.into());
    assert_eq!(answer, [chunks(&["하나"]), vec![cut]].concat());
}

#[tokio::test]
async fn says_so_when_nobody_answers_at_the_address() {
    let nobody = "http://127.0.0.1:1";
    let asking = asking_with(with_secret_key(b'a'), nobody, "gemma4").await;

    let answer = asking.ask(Stage::Prd, "질문").await;

    assert_eq!(answer, only_failed(FailureDetail::Unreachable));
}

#[tokio::test]
async fn says_so_when_the_server_does_not_know_the_model() {
    for refusal in [
        error(404, "model 'gemma4' not found"),
        error(400, "invalid model name"),
        error(400, "\"gemma4\" does not support chat"),
    ] {
        for ollama in [
            showing(refusal.clone()).await,
            chatting(refusal.clone()).await,
        ] {
            let answer = asking(&ollama).await.ask(Stage::Prd, "질문").await;
            assert_eq!(answer, only_failed(FailureDetail::UnknownModel));
        }
    }
}

#[tokio::test]
async fn every_other_error_is_the_servers() {
    let busy = "server busy, please try again.  maximum pending requests exceeded";
    for refusal in [
        error(503, busy),
        error(500, "llama runner process has terminated"),
        error(400, "모르는 오류"),
        Reply::new(404, "404 page not found"),
        Reply::new(200, "<html>다른 서버</html>\n"),
    ] {
        for ollama in [
            showing(refusal.clone()).await,
            chatting(refusal.clone()).await,
        ] {
            let answer = asking(&ollama).await.ask(Stage::Prd, "질문").await;
            assert_eq!(answer, only_failed(FailureDetail::ProviderError));
        }
    }
}

#[tokio::test]
async fn an_answer_that_breaks_off_is_a_failure_after_its_chunks() {
    let in_the_middle = "{\"error\":\"unexpected EOF\"}\n";
    for rest in [in_the_middle, "", "{\"message\":"] {
        let ollama = chatting(Reply::new(200, &[&line("하나"), rest].concat())).await;

        let answer = asking(&ollama).await.ask(Stage::Prd, "질문").await;

        let failed = only_failed(FailureDetail::ProviderError);
        assert_eq!(answer, [chunks(&["하나"]), failed].concat());
    }
}

#[tokio::test]
async fn says_so_when_the_model_rejects_the_settings() {
    let refusal = error(400, "\"gemma4\" does not support thinking");
    let ollama = chatting(refusal).await;

    let answer = asking(&ollama).await.ask(Stage::Prd, "질문").await;

    assert_eq!(answer, only_failed(FailureDetail::ModelRejectsSettings));
}

#[tokio::test]
async fn says_so_when_the_prompt_does_not_fit() {
    for message in [
        "the prompt is longer than the context length currently available to the model",
        "request exceeds the available context size",
    ] {
        let ollama = chatting(error(400, message)).await;
        let answer = asking(&ollama).await.ask(Stage::Prd, "질문").await;
        assert_eq!(answer, only_failed(FailureDetail::InputTooLong));
    }
}

#[tokio::test]
async fn a_cloud_name_sends_nothing() {
    let ollama = Ollama::start(Replies::default()).await;
    for model in ["gpt-oss:120b-cloud", "gemma4:cloud", "GLM-5:CLOUD"] {
        let asking = asking_with(with_secret_key(b'a'), &ollama.url, model).await;
        let answer = asking.ask(Stage::Prd, "질문").await;
        assert_eq!(answer, only_failed(FailureDetail::CloudModel));
    }
    assert!(ollama.paths().is_empty());
}

#[tokio::test]
async fn a_model_that_runs_elsewhere_is_not_sent_the_prompt() {
    let mut elsewhere = model_info(131_072, &["completion"]);
    elsewhere["remote_host"] = json!("https://ollama.com:443");
    let ollama = showing(Reply::json(&elsewhere)).await;

    let answer = asking(&ollama).await.ask(Stage::Prd, "비밀 질문").await;

    assert_eq!(answer, only_failed(FailureDetail::CloudModel));
    let received = ollama.received();
    let sent = received.iter().map(|request| request.body.to_string());
    assert!(!sent.collect::<String>().contains("비밀 질문"));
}

#[tokio::test]
async fn a_server_that_would_drop_the_beginning_of_a_prompt_is_not_sent_it() {
    for (version, is_new_enough) in [
        (json!({ "version": "0.12.5" }), false),
        (json!({ "version": "0.9.20" }), false),
        (json!({ "version": "이상한 값" }), false),
        (json!({}), false),
        (json!({ "version": "0.12.6" }), true),
        (json!({ "version": "0.13.0-rc1" }), true),
        (json!({ "version": "1.0" }), true),
    ] {
        let version = Reply::json(&version);
        let ollama = Ollama::start(Replies {
            version,
            ..Replies::default()
        });
        let ollama = ollama.await;

        let answer = asking(&ollama).await.ask(Stage::Prd, "질문").await;

        let was_sent = ollama.paths().contains(&"/api/chat".to_owned());
        assert_eq!(was_sent, is_new_enough);
        let refused = answer == only_failed(FailureDetail::ProviderError);
        assert_eq!(refused, !is_new_enough);
    }
}

#[tokio::test]
async fn a_server_that_points_elsewhere_is_not_followed() {
    let elsewhere = Ollama::start(Replies::default()).await;
    for status in [302, 307, 308] {
        let location = format!("{}/api/chat", elsewhere.url);
        let ollama = chatting(Reply::pointing(status, &location)).await;

        let answer = asking(&ollama).await.ask(Stage::Prd, "질문").await;

        assert_eq!(answer, only_failed(FailureDetail::ProviderError));
    }
    assert!(elsewhere.received().is_empty());
}

#[test]
fn waits_long_enough_for_the_model_to_load() {
    let limits = LocalModel::default().limits();
    assert_eq!(limits.first, Duration::from_secs(600));
    assert_eq!(limits.between, Duration::from_secs(120));
}

/// 한도 시간이 짧은 연결 부품만 있는 설정.
fn impatient() -> AiOptions {
    let limits = SignalLimits {
        first: Duration::from_millis(500),
        between: Duration::from_millis(100),
    };
    let line = ListedConnection {
        adapter: Some(std::sync::Arc::new(LocalModel::with_limits(limits))),
        ..listed(Provider::Local, Method::Local)
    };
    // 준비하며 Claude 의 키를 저장하는 서버는 이 목록을 쓰지 않는다.
    AiOptions {
        connections: ConnectionList::new(vec![line]),
        ..with_secret_key(b'a')
    }
}

/// 서버가 답을 붙들고 있던 것이 끊길 때까지 기다린다.
async fn wait_until_hung_up(ollama: &Ollama) {
    let hung_up = async {
        while !ollama.hung_up() {
            sleep(Duration::from_millis(10)).await;
        }
    };
    let waited = timeout(Duration::from_secs(5), hung_up).await;
    waited.expect("요청이 끊기지 않았다");
}

#[tokio::test]
async fn gives_up_and_hangs_up_when_the_server_goes_silent() {
    for said in [&[][..], &["하나"]] {
        let text: String = said.iter().map(|text| line(text)).collect();
        let ollama = chatting(Reply::holding(&text)).await;
        let asking = asking_with(impatient(), &ollama.url, "gemma4").await;

        let answer = asking.ask(Stage::Prd, "질문").await;

        let expected = [chunks(said), only_failed(FailureDetail::Timeout)].concat();
        assert_eq!(answer, expected);
        wait_until_hung_up(&ollama).await;
    }
}

#[tokio::test]
async fn hangs_up_when_the_reader_does() {
    let ollama = chatting(Reply::holding(&line("하나"))).await;
    let mut answer = asking(&ollama).await.start(Stage::Prd, "질문").await;
    assert_eq!(answer.next().await, Some(chunks(&["하나"])[0].clone()));
    assert!(!ollama.hung_up());

    drop(answer);

    wait_until_hung_up(&ollama).await;
}

#[tokio::test]
async fn what_the_model_thought_is_not_part_of_the_answer() {
    let thinking = json!({ "message": { "content": "", "thinking": "생각" }, "done": false });
    let lines = [format!("{thinking}\n"), line("답"), end("stop")];
    let ollama = chatting(Reply::new(200, &lines.concat())).await;

    let answer = asking(&ollama).await.ask(Stage::Prd, "질문").await;

    assert_eq!(answer, [chunks(&["답"]), vec![AnswerPart::Done]].concat());
}

#[tokio::test]
async fn the_key_of_another_ai_is_not_sent() {
    let ollama = Ollama::start(Replies::default()).await;

    asking(&ollama).await.ask(Stage::Prd, "질문").await;

    assert_eq!(
        ollama.paths(),
        ["/api/version", "/api/show", "/api/chat"]
    );
    for request in ollama.received() {
        let sent = format!("{} {}", request.headers, request.body);
        assert!(!sent.contains("sk-ant") && !sent.contains("authorization"));
    }
}

/// 프록시를 거치지 않는 테스트가 이 주소로 부른다. `NO_PROXY` 에 없는 이름이다.
fn by_name(ollama: &Ollama) -> String {
    ollama.url.replace("127.0.0.1", "localhost")
}

#[tokio::test]
async fn reaches_a_server_by_its_name() {
    let ollama = Ollama::start(Replies::default()).await;
    let asking = asking_with(with_secret_key(b'a'), &by_name(&ollama), "gemma4").await;

    let answer = asking.ask(Stage::Prd, "질문").await;

    assert_eq!(answer.last(), Some(&AnswerPart::Done));
    assert_eq!(ollama.received().len(), 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_proxy_in_the_environment_does_not_see_the_prompt() {
    let proxy = Ollama::start(Replies::default()).await;
    // 환경 변수는 프로세스마다 하나라, 바로 위의 테스트를 프록시를 정한 새 프로세스로 돌린다.
    let mut again = std::process::Command::new(std::env::current_exe().unwrap());
    again.args(["--exact", "ai_local_model::reaches_a_server_by_its_name"]);
    again.envs(["HTTP_PROXY", "http_proxy", "ALL_PROXY"].map(|name| (name, &proxy.url)));
    again.envs(["NO_PROXY", "no_proxy"].map(|name| (name, "127.0.0.1")));

    let output = tokio::task::spawn_blocking(move || again.output().unwrap()).await;

    assert!(proxy.received().is_empty());
    let output = String::from_utf8(output.unwrap().stdout).unwrap();
    assert!(output.contains("1 passed"), "{output}");
}
