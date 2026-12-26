use crate::api_error::ApiError;

/// 데이터 설계의 `agreements.body` 크기.
const MAX_LETTERS: usize = 500;

/// 합의로 삼을 수 있는 문장. 제안도 고친 합의도 이 모양이어야 한다.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sentence(String);

/// 문장으로 삼을 수 없는 까닭.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotASentence {
    Missing,
    TooLong,
}

impl Sentence {
    /// 앞뒤 빈칸을 떼고 줄바꿈을 빈칸 하나로 바꾼다. 비었거나 너무 길면 문장이 아니다.
    pub fn new(text: &str) -> Result<Self, NotASentence> {
        let lines = text.split(['\n', '\r']).map(str::trim);
        let lines: Vec<&str> = lines.filter(|line| !line.is_empty()).collect();
        let sentence = lines.join(" ");
        match sentence.chars().count() {
            0 => Err(NotASentence::Missing),
            1..=MAX_LETTERS => Ok(Self(sentence)),
            _ => Err(NotASentence::TooLong),
        }
    }

    /// 문장의 글자.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<NotASentence> for ApiError {
    fn from(reason: NotASentence) -> Self {
        match reason {
            NotASentence::Missing => Self::AgreementMissing,
            NotASentence::TooLong => Self::AgreementTooLong,
        }
    }
}
