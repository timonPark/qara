//! Claude 쪽이 답하지 않거나 온전히 답하지 않았을 때 무엇으로 끝나는가.
//! 근거는 `docs/qara-ai-connection.md` 5.4 의 본보기와 6.2 의 표다.
use qara_server::ai::{
    AiOptions, AnswerPart, ApiAccess, ApiKey, ConnectionList, Failure, FailureDetail, FailureKind,
    Stage,
};
use serde_json::json;

use crate::ai_ask::{Asking, chunks};
use crate::ai_connections::with_secret_key;
use crate::ai_server::{AiServer, Reply};
use crate::claude_api::{PIECE, ask, only_request};

/// 월 한도에 걸린 응답의 본문.
const SPEND_LIMIT: &str = r#"{"type":"error","error":{"type":"rate_limit_error","message":"You have reached your API usage limits: ...","details":{"error_code":"enforced_spend_limit_reached"}},"request_id":"req_1"}"#;
const NOT_FROM_CLAUDE: &str = "<html>다른 서버의 답</html>";

/// 오류의 종류와 글이 이것인 응답의 본문.
fn error_body(kind: &str, message: &str) -> String {
    json!({ "type": "error", "error": { "type": kind, "message": message } }).to_string()
}

/// 글이 이것인 400 의 본문.
fn bad_request(message: &str) -> String {
    error_body("invalid_request_error", message)
}

/// 이 상태 코드들과 본문들로 거절당하면 모두 이 실패로 끝나고, 다시 보내지 않는다.
async fn assert_refusals_end_with(expected: impl Into<Failure>, refusals: &[(u16, &str)]) {
    let expected = [AnswerPart::Failed(expected.into())];
    for (status, body) in refusals {
        let server = AiServer::start(Reply::new(*status, body)).await;
        assert_eq!(ask(&server).await, expected, "{status} {body}");
        only_request(&server);
    }
}

#[tokio::test]
async fn a_key_claude_does_not_accept() {
    let body = error_body("authentication_error", "invalid x-api-key");
    let refusals = [(401, body.as_str()), (401, NOT_FROM_CLAUDE)];
    assert_refusals_end_with(FailureDetail::ApiKeyRejected, &refusals).await;
}

#[tokio::test]
async fn a_model_claude_does_not_know() {
    let message = "The requested resource could not be found.";
    let body = error_body("not_found_error", message);
    assert_refusals_end_with(FailureDetail::UnknownModel, &[(404, &body)]).await;
}

#[tokio::test]
async fn a_usage_limit() {
    let own_limit = bad_request("You have reached your specified API usage limits.");
    let billing = error_body("billing_error", "...");
    let refusals = [
        (429, SPEND_LIMIT),
        (429, NOT_FROM_CLAUDE),
        (402, &billing),
        (400, &own_limit),
    ];
    assert_refusals_end_with(FailureKind::RateLimited, &refusals).await;
}

#[tokio::test]
async fn a_prompt_that_is_too_long() {
    let tokens = bad_request("prompt is too long: 1200000 tokens > 1000000 maximum");
    let refusals = [(400, tokens.as_str()), (413, NOT_FROM_CLAUDE)];
    assert_refusals_end_with(FailureDetail::InputTooLong, &refusals).await;
}

#[tokio::test]
async fn a_model_that_does_not_take_the_settings_is_not_asked_again_with_less() {
    for message in [
        "adaptive thinking is not supported on this model",
        "max_tokens: 128000 > 64000",
        "This model does not support the effort parameter.",
    ] {
        let refusals = [(400, bad_request(message))];
        let refusals = refusals
            .each_ref()
            .map(|(status, body)| (*status, body.as_str()));
        assert_refusals_end_with(FailureDetail::ModelRejectsSettings, &refusals).await;
    }
}

#[tokio::test]
async fn any_other_refusal() {
    let [unknown, broken, busy, forbidden] = [
        bad_request("처음 보는 오류"),
        error_body("api_error", "..."),
        error_body("overloaded_error", "Overloaded"),
        error_body("permission_error", "..."),
    ];
    let refusals = [
        (400, unknown.as_str()),
        (500, &broken),
        (529, &busy),
        (403, &forbidden),
        // Claude 가 한 답이 아니면 모델 때문인지 알 수 없다.
        (404, NOT_FROM_CLAUDE),
    ];
    assert_refusals_end_with(FailureDetail::ProviderError, &refusals).await;
}

/// 조각 하나 뒤에 이 실패로 끝난 답.
pub fn piece_then(failure: impl Into<Failure>) -> Vec<AnswerPart> {
    [chunks(&["하나"]), vec![AnswerPart::Failed(failure.into())]].concat()
}

/// 조각 하나 뒤에 이 이유로 멈춘 답을 받는다.
async fn ask_stopped_by(reason: &str) -> Vec<AnswerPart> {
    let stop = json!({ "type": "message_delta", "delta": { "stop_reason": reason } });
    let end = json!({ "type": "message_stop" });
    let events = format!("{PIECE}data: {stop}\n\ndata: {end}\n\n");
    ask(&AiServer::start(Reply::new(200, &events)).await).await
}

#[tokio::test]
async fn an_answer_that_did_not_reach_its_end_fails_after_its_chunks() {
    for reason in ["max_tokens", "model_context_window_exceeded"] {
        let answer = ask_stopped_by(reason).await;
        assert_eq!(answer, piece_then(FailureKind::Truncated), "{reason}");
    }
    let refused = ask_stopped_by("refusal").await;
    assert_eq!(refused, piece_then(FailureDetail::ProviderError));
}

/// 조각 하나 뒤에 이 오류가 온 답을 받는다. 연결은 열어 두어, 끊겨서가 아니라 오류를 읽어서 끝나는지 본다.
async fn ask_interrupted_by(kind: &str) -> Vec<AnswerPart> {
    let error = error_body(kind, "...");
    let events = format!("{PIECE}event: error\ndata: {error}\n\n");
    let held = Reply {
        hold: true,
        ..Reply::new(200, &events)
    };
    ask(&AiServer::start(held).await).await
}

#[tokio::test]
async fn an_error_in_the_middle_ends_the_answer_like_a_refusal() {
    let busy = ask_interrupted_by("overloaded_error").await;
    assert_eq!(busy, piece_then(FailureDetail::ProviderError));
    let limited = ask_interrupted_by("rate_limit_error").await;
    assert_eq!(limited, piece_then(FailureKind::RateLimited));
}

#[tokio::test]
async fn an_answer_cut_off_before_its_end() {
    let server = AiServer::start(Reply::new(200, PIECE)).await;
    let answer = ask(&server).await;
    assert_eq!(answer, piece_then(FailureDetail::ProviderError));
}

#[tokio::test]
async fn nobody_at_the_address() {
    let nobody = ApiAccess::test_server("http://127.0.0.1:1").unwrap();
    let options = AiOptions {
        connections: ConnectionList::calling(nobody),
        ..with_secret_key(b'a')
    };
    let answer = Asking::with(options).await.ask(Stage::Prd, "질문").await;
    let unreachable = FailureDetail::Unreachable.into();
    assert_eq!(answer, [AnswerPart::Failed(unreachable)]);
}

#[test]
fn a_key_in_a_message_is_masked() {
    let key = ApiKey::parse(r#"sk-"ant\1"#).unwrap();
    let message = r#"bad key sk-"ant\1"#;
    let in_json = json!({ "message": message }).to_string();
    for text in [message, in_json.as_str()] {
        let masked = key.mask(text);
        assert!(masked.contains("bad key [API 키]"), "{masked}");
    }
}
