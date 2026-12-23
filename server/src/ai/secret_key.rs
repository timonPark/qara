use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::Engine;
use base64::prelude::BASE64_STANDARD;

use super::api_key::ApiKey;
use super::kinds::Provider;
use crate::sessions::LoggedInAccount;

const NONCE_BYTES: usize = 12;

/// `.env` 의 `QARA_SECRET_KEY`. API 키를 암호화한다. 로그에 찍히지 않도록 Debug 를 붙이지 않는다.
#[derive(Clone)]
pub struct SecretKey([u8; 32]);

/// 암호화한 키가 있을 줄. 함께 묶어 암호화하므로 다른 줄로 옮긴 값은 풀리지 않는다.
#[derive(Clone, Copy)]
pub struct KeyOwner {
    pub account_id: i64,
    pub provider: Provider,
}

/// 암호화한 API 키. DB 에는 이것만 저장한다.
#[derive(sqlx::Type)]
#[sqlx(transparent)]
pub struct EncryptedApiKey(String);

impl SecretKey {
    /// 32바이트를 base64 로 적은 값이 아니면 받지 않는다.
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = BASE64_STANDARD.decode(text.trim()).ok()?;
        bytes.try_into().ok().map(Self)
    }

    /// 값마다 새 무작위 값(nonce)을 앞에 붙여 암호화한다.
    pub fn encrypt(&self, key: &ApiKey, owner: KeyOwner) -> EncryptedApiKey {
        let nonce = rand::random::<[u8; NONCE_BYTES]>();
        let aad = owner.bytes();
        let payload = Payload {
            msg: key.as_str().as_bytes(),
            aad: &aad,
        };
        let sealed = self.cipher().encrypt(&Nonce::from(nonce), payload);
        let sealed = sealed.expect("짧은 글의 암호화는 실패하지 않는다");
        EncryptedApiKey(BASE64_STANDARD.encode([&nonce[..], &sealed].concat()))
    }

    /// 원문을 되찾는다. 다른 비밀 키로 암호화했거나 다른 줄의 값이면 풀리지 않는다.
    pub fn decrypt(&self, encrypted: &EncryptedApiKey, owner: KeyOwner) -> Option<ApiKey> {
        let bytes = BASE64_STANDARD.decode(&encrypted.0).ok()?;
        let (nonce, sealed) = bytes.split_first_chunk::<NONCE_BYTES>()?;
        let aad = owner.bytes();
        let payload = Payload {
            msg: sealed,
            aad: &aad,
        };
        let opened = self.cipher().decrypt(&Nonce::from(*nonce), payload).ok()?;
        ApiKey::parse(&String::from_utf8(opened).ok()?)
    }

    /// 암호화와 풀기에 쓰는 것.
    fn cipher(&self) -> Aes256Gcm {
        Aes256Gcm::new(&self.0.into())
    }
}

impl KeyOwner {
    /// 로그인한 계정의, 이 AI 의 줄.
    pub fn new(account: &LoggedInAccount, provider: Provider) -> Self {
        let account_id = account.id;
        Self {
            account_id,
            provider,
        }
    }

    /// 줄마다 다른 바이트. 예: `[7,"claude"]`. 이 모양이 바뀌면 저장해 둔 키를 풀 수 없다.
    fn bytes(self) -> Vec<u8> {
        serde_json::to_vec(&(self.account_id, self.provider)).expect("숫자와 이름뿐이다")
    }
}
