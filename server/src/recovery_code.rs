use crate::secret_hash::SecretHash;

/// 헷갈리는 0, O, 1, I, L 이 없다.
const LETTERS: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
const GROUPS: usize = 3;
const GROUP_LENGTH: usize = 4;

/// 비밀번호를 잊었을 때 쓰는 코드의 원문. 로그에 찍히지 않도록 Debug 를 붙이지 않는다.
pub struct RecoveryCode {
    letters: String,
}

impl RecoveryCode {
    /// 추측할 수 없는 새 코드를 만든다.
    pub fn generate() -> Self {
        let letters = (0..GROUPS * GROUP_LENGTH)
            .map(|_| random_letter())
            .collect();
        Self { letters }
    }

    /// 사용자가 넣은 글자를 복구 코드로 바꾼다. 영문과 숫자만 보고 대소문자는 가리지 않는다.
    /// 길이가 다르면 `None` 이다.
    pub fn parse(typed: &str) -> Option<Self> {
        let letters: String = typed
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|letter| letter.to_ascii_uppercase())
            .collect();
        (letters.len() == GROUPS * GROUP_LENGTH).then_some(Self { letters })
    }

    /// 사용자에게 보여 주는 모양. 4자씩 `-` 로 나눈다.
    pub fn formatted(&self) -> String {
        let groups: Vec<&str> = (0..GROUPS)
            .map(|group| &self.letters[group * GROUP_LENGTH..][..GROUP_LENGTH])
            .collect();
        groups.join("-")
    }

    /// DB 에 저장할 해시. `-` 를 뺀 대문자로 해시해, 넣는 모양이 달라도 견줄 수 있게 한다.
    pub async fn hash(&self) -> SecretHash {
        SecretHash::of(&self.letters).await
    }

    /// 저장된 해시와 맞는가.
    pub async fn matches(&self, stored: SecretHash) -> bool {
        stored.matches(&self.letters).await
    }
}

/// 쓸 수 있는 글자 하나를 고르게 뽑는다.
fn random_letter() -> char {
    char::from(LETTERS[rand::random_range(0..LETTERS.len())])
}
