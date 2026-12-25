use serde::Deserialize;
use serde_json::{Map, Value};

/// 문맥 길이를 이 배수로 올린다. 값이 바뀔 때마다 서버가 모델을 다시 올리기 때문이다.
const CONTEXT_STEP: u64 = 32_768;
/// 문맥에서 답의 몫으로 남기는 토큰.
const ANSWER_TOKENS: u64 = 16_384;
/// 토큰 하나로 어림하는 글의 바이트 수.
const BYTES_PER_TOKEN: u64 = 3;

/// 서버가 알려 준 모델의 정보(`/api/show`). 모르는 칸은 넘긴다.
#[derive(Deserialize)]
pub struct ShownModel {
    /// 할 수 있는 일들.
    #[serde(default)]
    capabilities: Vec<String>,
    /// 모델이 실제로 도는 다른 서버. 이 서버에서 돌면 비어 있다.
    #[serde(default)]
    remote_host: String,
    #[serde(default)]
    model_info: Map<String, Value>,
}

impl ShownModel {
    /// 이 글을 보낼 때 요청에 넣을 문맥 길이. 식과 값의 근거는 `docs/qara-ai-connection.md` 4.3 에 있다.
    pub fn context_for(&self, prompt: &str) -> u64 {
        let needed = (prompt.len() as u64).div_ceil(BYTES_PER_TOKEN) + ANSWER_TOKENS;
        let rounded = needed.next_multiple_of(CONTEXT_STEP);
        rounded.min(self.max_context().unwrap_or(u64::MAX))
    }

    /// 이 서버가 글을 다른 서버로 넘기는가.
    pub fn runs_elsewhere(&self) -> bool {
        !self.remote_host.is_empty()
    }

    /// 답하기 전에 생각할 수 있는가.
    pub fn can_think(&self) -> bool {
        self.capabilities.iter().any(|name| name == "thinking")
    }

    /// 모델이 받는 가장 긴 문맥. 칸의 이름은 모델의 구조마다 다르다. 예: `llama.context_length`
    fn max_context(&self) -> Option<u64> {
        let architecture = self.model_info.get("general.architecture")?.as_str()?;
        let max = self.model_info.get(&format!("{architecture}.context_length"));
        max?.as_u64()
    }
}
