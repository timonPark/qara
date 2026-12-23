use crate::secret_hash::SecretHash;

const LENGTH: usize = 6;

/// 비밀번호를 잊었을 때 메일로 보내는 숫자 코드의 원문. 로그에 찍히지 않도록 Debug 를 붙이지 않는다.
pub struct ResetCode(String);

impl ResetCode {
    /// 추측할 수 없는 새 코드를 만든다.
    pub fn generate() -> Self {
        Self(format!("{:06}", rand::random_range(0..1_000_000)))
    }

    /// 사용자가 넣은 글자를 코드로 바꾼다. 빈칸처럼 숫자가 아닌 글자는 버린다. 길이가 다르면 `None` 이다.
    pub fn parse(typed: &str) -> Option<Self> {
        let digits: String = typed.chars().filter(char::is_ascii_digit).collect();
        (digits.len() == LENGTH).then_some(Self(digits))
    }

    /// 메일에 적을 글자.
    pub fn as_str(&self) -> &str {
        &self.0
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
