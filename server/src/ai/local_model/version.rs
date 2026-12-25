use serde::Deserialize;

/// 긴 글의 앞부분을 버리지 않게 하는 설정(`shift`)이 생긴 버전. 옛 버전은 그 설정을 말없이 무시한다.
const OLDEST: [u64; 3] = [0, 12, 6];

/// 서버가 알려 준 버전(`/api/version`).
#[derive(Deserialize)]
pub struct ServerVersion {
    #[serde(default)]
    version: String,
}

impl ServerVersion {
    /// qara 가 글을 보내도 되는 버전인가. 읽을 수 없는 버전이면 아니다.
    pub fn is_new_enough(&self) -> bool {
        let parts = self.version.split(['.', '-', '+']);
        let numbers: Vec<u64> = parts.map_while(|part| part.parse().ok()).collect();
        numbers.as_slice() >= OLDEST.as_slice()
    }
}
