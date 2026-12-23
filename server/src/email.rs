/// 데이터 설계의 `accounts.email` 크기.
const MAX_LENGTH: usize = 254;

/// 로그인 아이디로 쓰는 이메일. 앞뒤 빈칸을 떼고 소문자로 바꾼 모양으로만 존재한다.
#[derive(sqlx::Type)]
#[sqlx(transparent)]
pub struct Email(String);

impl Email {
    /// 사용자가 넣은 글자를 이메일로 바꾼다. 이메일 모양이 아니면 `None` 이다.
    pub fn parse(typed: &str) -> Option<Self> {
        let email = typed.trim().to_lowercase();
        let fits = email.chars().count() <= MAX_LENGTH;
        (fits && looks_like_email(&email)).then_some(Self(email))
    }

    /// 메일을 보낼 주소.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// 오타를 잡는 정도로만 본다: `이름@도메인.끝` 모양이고 빈칸이 없다.
fn looks_like_email(text: &str) -> bool {
    let invisible = |letter: char| letter.is_whitespace() || letter.is_control();
    text.split_once('@').is_some_and(|(name, domain)| {
        !name.is_empty() && looks_like_domain(domain) && !text.contains(invisible)
    })
}

/// 점으로 나눈 조각이 둘 이상이고 모두 비어 있지 않다.
fn looks_like_domain(text: &str) -> bool {
    text.contains('.') && !text.contains('@') && text.split('.').all(|label| !label.is_empty())
}
