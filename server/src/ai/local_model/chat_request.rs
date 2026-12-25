use serde::Serialize;

use super::shown_model::ShownModel;

/// `/api/chat` 에 보내는 것.
#[derive(Serialize)]
pub struct ChatRequest<'a> {
    model: &'a str,
    messages: [Message<'a>; 1],
    stream: bool,
    /// `shift` 와 함께 꺼야 한다. 하나라도 켜져 있으면 서버가 긴 글의 앞부분을 말없이 버린다.
    truncate: bool,
    shift: bool,
    /// 생각을 지원하지 않는 모델에는 넣지 않는다.
    #[serde(skip_serializing_if = "Option::is_none")]
    think: Option<bool>,
    options: Options,
}

/// 보낼 말.
#[derive(Serialize)]
struct Message<'a> {
    role: &'a str,
    content: &'a str,
}

/// 모델을 돌리는 설정.
#[derive(Serialize)]
struct Options {
    num_ctx: u64,
}

impl<'a> ChatRequest<'a> {
    /// 이 모델에 글 하나를 보내는 요청.
    pub fn new(model: &'a str, prompt: &'a str, shown: &ShownModel) -> Self {
        let role = "user";
        let content = prompt;
        let num_ctx = shown.context_for(prompt);
        Self {
            model,
            messages: [Message { role, content }],
            stream: true,
            truncate: false,
            shift: false,
            think: shown.can_think().then_some(false),
            options: Options { num_ctx },
        }
    }
}
