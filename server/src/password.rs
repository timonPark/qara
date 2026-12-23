use crate::secret_hash::SecretHash;

const MIN_LENGTH: usize = 8;

/// 길이를 확인한 비밀번호의 원문. 로그에 찍히지 않도록 Debug 를 붙이지 않는다.
pub struct Password(String);

impl Password {
    /// 8자보다 짧으면 `None` 이다. 바이트가 아니라 글자를 센다.
    pub fn parse(typed: String) -> Option<Self> {
        (typed.chars().count() >= MIN_LENGTH).then_some(Self(typed))
    }

    /// DB 에 저장할 해시.
    pub async fn hash(&self) -> SecretHash {
        SecretHash::of(&self.0).await
    }

    /// 저장된 해시와 맞는가.
    pub async fn matches(&self, stored: SecretHash) -> bool {
        stored.matches(&self.0).await
    }
}
