use super::Ai;
use super::adapter::{AdapterRequest, ConnectionValues};
use super::answer::{Answer, answer_from, failed_answer};
use super::api_key::ApiKey;
use super::failure::FailureDetail;
use super::kinds::{Level, Method, Stage};
use super::secret_key::{EncryptedApiKey, KeyOwner};
use super::store::{ChosenSettings, StoredConnection, chosen_settings, stored_connection};
use crate::api_error::ApiError;

/// 요금과 사용량이 적게 들도록 짧은 답을 부탁한다.
const CHECK_PROMPT: &str = "연결을 확인합니다. \"확인\"이라고만 답해 주세요.";

/// 보낼 글과, 그 글이 속한 단계 종류.
struct Question {
    stage: Option<Stage>,
    prompt: String,
}

impl Ai {
    /// 이 계정이 고른 AI 를, 저장한 연결과 그 단계에 고른 답변 수준으로 부른다. 스스로 다시 시도하지 않는다.
    /// 대화의 앞 내용이나 지시문은 부르는 쪽이 글 하나로 엮어 넘긴다.
    /// 설정이 모자란 것은 답의 실패로 알리고, DB 를 읽지 못한 것만 오류로 돌려준다.
    pub async fn ask(
        &self,
        account_id: i64,
        stage: Stage,
        prompt: &str,
    ) -> Result<Answer, ApiError> {
        let stage = Some(stage);
        let prompt = prompt.to_owned();
        self.call(account_id, Question { stage, prompt }).await
    }

    /// 지금 저장된 연결이 되는지 보려고 짧은 글 하나를 보낸다. 단계에 속하지 않아 답변 수준도 없다.
    pub async fn check(&self, account_id: i64) -> Result<Answer, ApiError> {
        let stage = None;
        let prompt = CHECK_PROMPT.to_owned();
        self.call(account_id, Question { stage, prompt }).await
    }

    /// 단계의 호출과 연결 확인이 함께 지나는 길.
    async fn call(&self, account_id: i64, question: Question) -> Result<Answer, ApiError> {
        let ChosenSettings { provider, levels } = chosen_settings(&self.pool, account_id).await?;
        let level = question.stage.and_then(|stage| levels.of(stage));
        let owner = KeyOwner {
            account_id,
            provider,
        };
        let saved = stored_connection(&self.pool, owner).await?;
        let answer = self.start(owner, saved, level, question);
        Ok(answer.unwrap_or_else(|detail| failed_answer(detail.into())))
    }

    /// 이 연결의 연결 부품을 부른다. 부르기 전에 모자란 것이 있으면 그 원인을 돌려준다.
    fn start(
        &self,
        owner: KeyOwner,
        saved: Option<StoredConnection>,
        level: Option<Level>,
        question: Question,
    ) -> Result<Answer, FailureDetail> {
        let request = self.request(owner, saved, level, question)?;
        let listed = self.connections.find(request.provider, request.method);
        let adapter = listed.and_then(|line| line.adapter.as_ref());
        let adapter = adapter.ok_or(FailureDetail::AdapterMissing)?;
        Ok(answer_from(adapter.call(request), adapter.limits()))
    }

    /// 연결 부품에 넘길 것을 모은다. 저장한 연결이 없으면 처음에 골라져 있는 연결 방식으로 본다.
    fn request(
        &self,
        owner: KeyOwner,
        saved: Option<StoredConnection>,
        level: Option<Level>,
        question: Question,
    ) -> Result<AdapterRequest, FailureDetail> {
        let provider = owner.provider;
        let first_method = || self.connections.first_method(provider);
        let saved = saved.or_else(|| first_method().map(StoredConnection::unsaved));
        let saved = saved.ok_or(FailureDetail::AdapterMissing)?;
        Ok(AdapterRequest {
            provider,
            method: saved.method,
            stage: question.stage,
            level,
            connection: self.connection_values(owner, saved)?,
            prompt: question.prompt,
        })
    }

    /// 연결 부품에 넘길 값. 그 연결 방식이 쓰지 않는 값은 저장돼 있어도 넘기지 않는다.
    fn connection_values(
        &self,
        owner: KeyOwner,
        saved: StoredConnection,
    ) -> Result<ConnectionValues, FailureDetail> {
        Ok(match saved.method {
            Method::Subscription => ConnectionValues::default(),
            Method::Api => ConnectionValues {
                api_key: Some(self.read_key(owner, saved.api_key)?),
                model: saved.model,
                base_url: None,
            },
            Method::Local => ConnectionValues {
                api_key: None,
                base_url: Some(saved.base_url.ok_or(FailureDetail::NoBaseUrl)?),
                model: Some(saved.model.ok_or(FailureDetail::NoModel)?),
            },
        })
    }

    /// 저장된 키의 원문.
    fn read_key(
        &self,
        owner: KeyOwner,
        stored: Option<EncryptedApiKey>,
    ) -> Result<ApiKey, FailureDetail> {
        let encrypted = stored.ok_or(FailureDetail::NoApiKey)?;
        let secret_key = self.secret_key.as_ref();
        let api_key = secret_key.and_then(|secret_key| secret_key.decrypt(&encrypted, owner));
        api_key.ok_or(FailureDetail::ApiKeyUnreadable)
    }
}
