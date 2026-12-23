use std::net::Ipv4Addr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

/// 메일을 보내는 qara 의 계정. 가짜 메일 서버는 이 비밀번호로만 로그인된다.
pub const SENDER: &str = "qara@example.com";
pub const SENDER_PASSWORD: &str = "abcd efgh ijkl mnop";

/// 진짜 메일을 보내지 않도록 대신 받는 가짜 메일 서버.
#[derive(Clone)]
pub struct Inbox {
    pub url: String,
    is_down: Arc<AtomicBool>,
    mails: Arc<Mutex<Vec<String>>>,
}

impl Inbox {
    /// 비어 있는 포트로 띄운다.
    pub async fn open() -> Self {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let url = format!("smtp://{}", listener.local_addr().unwrap());
        let mails = Arc::new(Mutex::new(Vec::new()));
        let is_down = Arc::new(AtomicBool::new(false));
        let inbox = Self {
            url,
            is_down,
            mails,
        };
        let receiving = inbox.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                receiving.receive(stream).await;
            }
        });
        inbox
    }

    /// 한 연결로 온 메일을 받는다.
    async fn receive(&self, stream: TcpStream) {
        let mut stream = BufReader::new(stream);
        stream.write_all(b"220 fake\r\n").await.unwrap();
        let mut line = String::new();
        while stream.read_line(&mut line).await.is_ok_and(|size| size > 0) {
            if line.starts_with("DATA") {
                stream.write_all(b"354 go\r\n").await.unwrap();
                let mail = read_mail(&mut stream).await;
                self.mails.lock().unwrap().push(mail);
            }
            let answer = self.answer_to(&line);
            stream.write_all(answer.as_bytes()).await.unwrap();
            line.clear();
        }
    }

    /// 이제부터 로그인을 거절해 메일을 보낼 수 없게 한다.
    pub fn go_down(&self) {
        self.is_down.store(true, Ordering::Relaxed);
    }

    /// 명령 한 줄에 할 답.
    fn answer_to(&self, line: &str) -> &'static str {
        let login = BASE64_STANDARD.encode(format!("\0{SENDER}\0{SENDER_PASSWORD}"));
        let accepts = !self.is_down.load(Ordering::Relaxed) && line.contains(&login);
        match line.split_whitespace().next() {
            Some("EHLO") => "250-fake\r\n250 AUTH PLAIN\r\n",
            Some("AUTH") if !accepts => "535 bad credentials\r\n",
            Some("AUTH") => "235 ok\r\n",
            _ => "250 ok\r\n",
        }
    }

    /// 이 주소로 온 메일들.
    pub fn mails_to(&self, email: &str) -> Vec<String> {
        let mails = self.mails.lock().unwrap();
        let to = format!("To: {email}\r\n");
        mails
            .iter()
            .filter(|mail| mail.contains(&to))
            .cloned()
            .collect()
    }

    /// 이 주소로 온 마지막 메일의 코드. 숫자 6자리만 있는 줄이다.
    pub fn last_code_to(&self, email: &str) -> String {
        let mail = self.mails_to(email).pop().unwrap();
        let is_code = |line: &&str| line.len() == 6 && line.chars().all(|c| c.is_ascii_digit());
        body_of(&mail).lines().find(is_code).unwrap().to_owned()
    }
}

/// 메일의 본문. 한글이 있어 base64 로 온다.
fn body_of(mail: &str) -> String {
    let (_, body) = mail.split_once("\r\n\r\n").unwrap();
    let encoded: String = body.trim_end_matches(".\r\n").split_whitespace().collect();
    String::from_utf8(BASE64_STANDARD.decode(encoded).unwrap()).unwrap()
}

/// 점 하나만 있는 줄까지 읽는다.
async fn read_mail(stream: &mut BufReader<TcpStream>) -> String {
    let mut mail = String::new();
    while !mail.ends_with("\r\n.\r\n") {
        stream.read_line(&mut mail).await.unwrap();
    }
    mail
}
