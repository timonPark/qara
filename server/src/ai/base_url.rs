use reqwest::Url;

use crate::api_error::ApiError;

/// `base_url` 칸에 들어가는 길이.
const MAX_LETTERS: usize = 255;

/// 로컬 모델의 서버 주소.
#[derive(sqlx::Type)]
#[sqlx(transparent)]
pub struct BaseUrl(String);

impl BaseUrl {
    /// 앞뒤 빈칸을 떼고, 나머지는 적은 그대로 둔다. `http://` 나 `https://` 로 시작하는 주소만 받는다.
    pub fn parse(typed: &str) -> Result<Self, ApiError> {
        let address = typed.trim();
        if !is_web_address(address) {
            return Err(ApiError::InvalidBaseUrl);
        }
        if address.chars().count() > MAX_LETTERS {
            return Err(ApiError::BaseUrlTooLong);
        }
        Ok(Self(address.to_owned()))
    }
}

/// 요청을 보낼 수 있는 주소인가. `Url` 은 `http:이름` 도 고쳐 받아들이므로 앞부분을 따로 본다.
fn is_web_address(address: &str) -> bool {
    let lower = address.to_ascii_lowercase();
    let has_scheme = ["http://", "https://"].iter().any(|s| lower.starts_with(s));
    has_scheme && !address.contains(char::is_whitespace) && Url::parse(address).is_ok()
}
