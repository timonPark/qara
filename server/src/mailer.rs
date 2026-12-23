use std::time::Duration;

use lettre::message::{Mailbox, header::ContentType};
use lettre::transport::smtp::Error;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use tokio::time::timeout;

use crate::api_error::ApiError;
use crate::email::Email;
use crate::reset_code::ResetCode;

type Transport = AsyncSmtpTransport<Tokio1Executor>;

/// 메일 회사가 답하지 않아도 화면이 먼저 끊지 않게 이만큼만 기다린다.
const TIMEOUT: Duration = Duration::from_secs(20);

/// 메일을 보낼 계정과 서버. 비밀번호가 로그에 찍히지 않도록 Debug 를 붙이지 않는다.
pub struct MailSettings {
    /// 예: `smtps://smtp.gmail.com:465`
    pub server_url: String,
    pub address: String,
    pub password: String,
}

/// 메일을 보낸다. 보내는 계정을 설정하지 않았으면 보내려 할 때 그렇다고 알린다.
#[derive(Clone)]
pub struct Mailer(Option<Sender>);

/// 보내는 주소와 메일 서버.
#[derive(Clone)]
pub struct Sender {
    transport: Transport,
    from: Mailbox,
}

impl Mailer {
    /// 주소나 비밀번호가 비어 있으면 메일 없이 켜진다. 주소나 서버의 모양이 틀렸으면 이유를 돌려준다.
    pub fn new(settings: MailSettings) -> Result<Self, String> {
        if settings.address.is_empty() || settings.password.is_empty() {
            return Ok(Self(None));
        }
        let address = settings.address.parse();
        let address = address.map_err(|_| "MAIL_ADDRESS 가 이메일 주소가 아니다")?;
        let from = Mailbox::new(Some("qara".to_owned()), address);
        let transport = Transport::from_url(&settings.server_url);
        let transport = transport.map_err(|_| "MAIL_SERVER_URL 이 메일 서버의 주소가 아니다")?;
        let credentials = Credentials::new(settings.address, settings.password);
        let transport = transport.credentials(credentials).build();
        Ok(Self(Some(Sender { transport, from })))
    }

    /// 보내는 계정. 설정하지 않았으면 그렇다고 알린다.
    pub fn require_sender(&self) -> Result<&Sender, ApiError> {
        self.0.as_ref().ok_or(ApiError::MailNotConfigured)
    }
}

impl Sender {
    /// 초기화 코드를 적은 메일. 코드는 옮겨 적기 쉽게 한 줄에 따로 둔다.
    pub fn write_reset_code(&self, to: &Email, code: &ResetCode) -> Result<Message, ApiError> {
        let to = to.as_str().parse().map_err(|_| ApiError::InvalidEmail)?;
        let message = Message::builder()
            .from(self.from.clone())
            .to(Mailbox::new(None, to))
            .subject("qara 비밀번호 초기화 코드")
            .header(ContentType::TEXT_PLAIN)
            .body(format!(
                "qara 에서 비밀번호를 다시 정하려면 아래 코드를 넣어 주세요.\n\n{}\n\n코드는 10분 동안 한 번만 쓸 수 있습니다.\n직접 요청하지 않았다면 이 메일을 지우셔도 됩니다. 비밀번호는 바뀌지 않습니다.\n",
                code.as_str()
            ));
        message.map_err(|_| ApiError::Internal)
    }

    /// 메일을 보낸다.
    pub async fn send(&self, message: Message) -> Result<(), ApiError> {
        within_timeout(self.transport.send(message)).await
    }

    /// 보내지는 않고, 메일 서버에 로그인되는지만 확인한다.
    pub async fn check(&self) -> Result<(), ApiError> {
        within_timeout(self.transport.test_connection()).await
    }
}

/// 메일 서버와 하는 일을 정해 둔 시간 안에 끝낸다. 자세한 이유는 로그에만 남긴다.
async fn within_timeout<Answer>(
    work: impl Future<Output = Result<Answer, Error>>,
) -> Result<(), ApiError> {
    let reason = match timeout(TIMEOUT, work).await {
        Ok(Ok(_)) => return Ok(()),
        Ok(Err(error)) => error.to_string(),
        Err(_) => "메일 서버가 답하지 않는다".to_owned(),
    };
    eprintln!("메일을 보내지 못했다: {reason}");
    Err(ApiError::MailUnavailable)
}
