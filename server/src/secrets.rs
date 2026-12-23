//! 비밀번호, 복구 코드, 로그인 토큰을 만들고 해시한다. 원문은 저장하거나 로그에 남기지 않는다.

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use sha2::{Digest, Sha256};

/// 헷갈리는 0, O, 1, I, L 이 없다.
const RECOVERY_CODE_LETTERS: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";

/// 비밀번호나 복구 코드의 Argon2id 해시. 일부러 오래 걸리는 계산이라 다른 요청을 막지 않게 따로 돌린다.
pub async fn hash(secret: String) -> String {
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(secret.as_bytes())
            .expect("기본 설정의 해시는 실패하지 않는다")
            .to_string()
    })
    .await
    .expect("해시 작업이 중단됐다")
}

pub async fn verify(secret: String, hash: String) -> bool {
    tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hash).is_ok_and(|hash| {
            Argon2::default()
                .verify_password(secret.as_bytes(), &hash)
                .is_ok()
        })
    })
    .await
    .expect("해시 작업이 중단됐다")
}

/// 새 복구 코드. 4자씩 `-` 로 나눈 12자다.
pub fn new_recovery_code() -> String {
    let group = || -> String {
        (0..4)
            .map(|_| {
                let index = rand::random_range(0..RECOVERY_CODE_LETTERS.len());
                char::from(RECOVERY_CODE_LETTERS[index])
            })
            .collect()
    };
    [group(), group(), group()].join("-")
}

/// 복구 코드를 해시하거나 견주기 전의 모양. `-` 와 빈칸, 대소문자를 가리지 않는다.
pub fn normalize_recovery_code(code: &str) -> String {
    code.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|letter| letter.to_ascii_uppercase())
        .collect()
}

pub fn new_token() -> String {
    hex(&rand::random::<[u8; 32]>())
}

/// 토큰은 추측할 수 없는 무작위 값이라 빠른 해시로 충분하다.
pub fn hash_token(token: &str) -> String {
    hex(&Sha256::digest(token))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_code_is_three_groups_without_confusing_letters() {
        for _ in 0..1000 {
            let code = new_recovery_code();
            let groups: Vec<&str> = code.split('-').collect();
            assert_eq!(groups.len(), 3, "{code}");
            for group in groups {
                assert_eq!(group.len(), 4, "{code}");
                assert!(
                    group.chars().all(|letter| {
                        (letter.is_ascii_uppercase() || letter.is_ascii_digit())
                            && !"0O1IL".contains(letter)
                    }),
                    "{code}"
                );
            }
        }
    }

    #[test]
    fn recovery_code_ignores_case_and_dashes() {
        assert_eq!(normalize_recovery_code("abcd-2345 efgh"), "ABCD2345EFGH");
    }

    #[tokio::test]
    async fn verify_accepts_only_the_hashed_secret() {
        let hashed = hash("secret".into()).await;
        assert!(verify("secret".into(), hashed.clone()).await);
        assert!(!verify("Secret".into(), hashed).await);
        assert!(!verify("secret".into(), "not a hash".into()).await);
    }

    #[test]
    fn tokens_are_hashed_with_sha256() {
        assert_eq!(
            hash_token("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_ne!(new_token(), new_token());
    }
}
