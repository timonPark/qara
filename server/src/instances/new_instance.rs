use serde::Deserialize;

use crate::api_error::ApiError;

/// 데이터 설계의 `instances.name` 크기.
const MAX_NAME_LETTERS: usize = 100;

/// 인스턴스를 만들 때 받는 값.
#[derive(Deserialize)]
pub struct NewInstance {
    name: String,
    /// 지금 불편한 점.
    first_message: String,
}

impl NewInstance {
    /// 앞뒤 빈칸을 뗀 이름. 비었거나 너무 길면 거절한다.
    pub fn name(&self) -> Result<&str, ApiError> {
        let name = self.name.trim();
        match name.chars().count() {
            0 => Err(ApiError::NameMissing),
            1..=MAX_NAME_LETTERS => Ok(name),
            _ => Err(ApiError::NameTooLong),
        }
    }

    /// 앞뒤 빈칸을 뗀 첫 말. 비었으면 거절하고, 길이는 막지 않는다.
    pub fn first_message(&self) -> Result<&str, ApiError> {
        let first_message = self.first_message.trim();
        if first_message.is_empty() {
            return Err(ApiError::FirstMessageMissing);
        }
        Ok(first_message)
    }
}
