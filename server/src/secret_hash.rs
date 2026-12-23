use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};

/// 비밀번호나 초기화 코드의 Argon2id 해시. DB 에는 원문이 아니라 이것만 저장한다.
#[derive(sqlx::Type)]
#[sqlx(transparent)]
pub struct SecretHash(String);

impl SecretHash {
    /// 원문을 해시한다. 일부러 오래 걸리는 계산이라 다른 요청을 막지 않게 따로 돌린다.
    pub async fn of(secret: &str) -> Self {
        let secret = secret.to_owned();
        let hashing = tokio::task::spawn_blocking(move || hash(&secret));
        Self(hashing.await.expect("해시 작업이 중단됐다"))
    }

    /// 이 해시를 만든 원문인가.
    pub async fn matches(self, secret: &str) -> bool {
        let secret = secret.to_owned();
        let checking = tokio::task::spawn_blocking(move || matches(&secret, &self.0));
        checking.await.expect("해시 작업이 중단됐다")
    }
}

/// 원문이 해시와 맞는가. 읽을 수 없는 해시는 맞지 않는 것으로 본다.
fn matches(secret: &str, hash: &str) -> bool {
    PasswordHash::new(hash).is_ok_and(|hash| {
        Argon2::default()
            .verify_password(secret.as_bytes(), &hash)
            .is_ok()
    })
}

/// 무작위 소금을 넣어 해시한다.
fn hash(secret: &str) -> String {
    Argon2::default()
        .hash_password(secret.as_bytes())
        .expect("기본 설정의 해시는 실패하지 않는다")
        .to_string()
}
