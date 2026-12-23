/// 암호화한 값이 `api_key` 칸(512자)에 들어가는 길이.
const MAX_LETTERS: usize = 300;

/// AI 회사의 API 키 원문. 로그에 찍히지 않도록 Debug 를 붙이지 않는다.
pub struct ApiKey(String);

impl ApiKey {
    /// 앞뒤 빈칸을 뗀다. 비었거나, 너무 길거나, 요청의 헤더에 실을 수 없는 글자가 있으면 받지 않는다.
    pub fn parse(text: &str) -> Option<Self> {
        let key = text.trim();
        let is_key =
            (1..=MAX_LETTERS).contains(&key.len()) && key.bytes().all(|b| b.is_ascii_graphic());
        is_key.then(|| Self(key.to_owned()))
    }

    /// AI 회사로 보내는 요청에 실을 원문.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
