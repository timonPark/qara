use std::time::Duration;

use lettre::message::{Mailbox, header::ContentType};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use crate::api_error::ApiError;
use crate::email::Email;
use crate::reset_code::ResetCode;

type Transport = AsyncSmtpTransport<Tokio1Executor>;

/// 메일을 보낼 계정과 서버. 비밀번호가 로그에 찍히지 않도록 Debug 를 붙이지 않는다.
pub struct MailSettings {
    /// 예: `smtps://smtp.gmail.com:465`
    pub server_url: String,
    pub address: String,
    /// 비어 있으면 로그인하지 않고 보낸다. 테스트의 가짜 서버가 그렇다.
    pub password: String,
}

/// 메일을 보낸다. 계정을 설정하지 않았으면 보내려 할 때 그렇다고 알린다.
#[derive(Clone)]
pub struct Mailer(Option<Account>);

/// 보내는 주소와 메일 서버.
#[derive(Clone)]
pub struct Account {
    transport: Transport,
    from: Mailbox,
}

impl Mailer {
    /// 주소가 비어 있으면 메일 없이도 서버는 켜진다. 주소나 서버의 모양이 틀렸으면 이유를 돌려준다.
    pub fn new(settings: MailSettings) -> Result<Self, String> {
        if settings.address.is_empty() {
            return Ok(Self(None));
        }
        let address = settings.address.parse();
        let address = address.map_err(|_| "MAIL_ADDRESS 가 이메일 주소가 아니다")?;
        let from = Mailbox::new(Some("qara".to_owned()), address);
        let transport = connect(settings)?;
        Ok(Self(Some(Account { transport, from })))
    }

    /// 메일을 보낼 계정. 설정하지 않았으면 그렇다고 알린다.
    pub fn require_account(&self) -> Result<&Account, ApiError> {
        self.0.as_ref().ok_or(ApiError::MailNotConfigured)
    }

    /// 비밀번호를 다시 정할 코드를 보낸다.
    pub async fn send_reset_code(&self, to: &Email, code: &ResetCode) -> Result<(), ApiError> {
        let account = self.require_account()?;
        let message = reset_code_message(account.from.clone(), to, code)?;
        account.transport.send(message).await.map_err(|error| {
            eprintln!("메일을 보내지 못했다: {error}");
            ApiError::MailUnavailable
        })?;
        Ok(())
    }
}

/// 메일 서버에 보낼 준비를 한다. 실제 연결은 보낼 때 한다.
fn connect(settings: MailSettings) -> Result<Transport, String> {
    let transport = Transport::from_url(&settings.server_url);
    let transport = transport.map_err(|_| "MAIL_SERVER_URL 이 메일 서버의 주소가 아니다")?;
    let transport = transport.timeout(Some(Duration::from_secs(10)));
    if settings.password.is_empty() {
        return Ok(transport.build());
    }
    let credentials = Credentials::new(settings.address, settings.password);
    Ok(transport.credentials(credentials).build())
}

/// 코드를 적은 메일. 코드는 옮겨 적기 쉽게 한 줄에 따로 둔다.
fn reset_code_message(from: Mailbox, to: &Email, code: &ResetCode) -> Result<Message, ApiError> {
    let to = to.as_str().parse().map_err(|_| ApiError::InvalidEmail)?;
    let message = Message::builder()
        .from(from)
        .to(Mailbox::new(None, to))
        .subject("qara 비밀번호 초기화 코드")
        .header(ContentType::TEXT_PLAIN)
        .body(format!(
            "qara 에서 비밀번호를 다시 정하려면 아래 코드를 넣어 주세요.\n\n{}\n\n코드는 10분 동안 한 번만 쓸 수 있습니다.\n직접 요청하지 않았다면 이 메일을 지우셔도 됩니다. 비밀번호는 바뀌지 않습니다.\n",
            code.as_str()
        ));
    message.map_err(|_| ApiError::Internal)
}
