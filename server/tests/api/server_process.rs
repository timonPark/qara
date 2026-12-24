//! 서버를 실행 파일로 켜서, 켜고 끄는 일과 로그를 본다.
use std::process::Stdio;
use std::time::Duration;

use reqwest::Method as Http;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::io::AsyncReadExt;
use tokio::net::TcpListener;
use tokio::process::{Child, Command};
use tokio::time::sleep;

use crate::account::Account;
use crate::claude_code::{hanging_cli, wait_until_gone};
use crate::server::migrated_pool;
use crate::test_cli::{ANTIGRAVITY, CLAUDE, CODEX, Imitated, TestCli};

/// 켜 둔 서버와 그 주소.
struct Running {
    server: Child,
    base: String,
}

impl Running {
    /// 이 CLI 를 쓰는 서버를 켜고, 받을 준비가 될 때까지 기다린다.
    async fn start(cli: &TestCli) -> Self {
        let port = free_port().await;
        let server = Self::command(cli, port).spawn().unwrap();
        let base = format!("http://127.0.0.1:{port}");
        while reqwest::get(format!("{base}/health")).await.is_err() {
            sleep(Duration::from_millis(20)).await;
        }
        Self { server, base }
    }

    /// 실제 AI 대신 이 CLI 만 부르는 서버를 켜는 명령.
    fn command(cli: &TestCli, port: u16) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_qara-server"));
        command
            .env("DATABASE_URL", std::env::var("TEST_DATABASE_URL").unwrap())
            .env("SERVER_PORT", port.to_string())
            .env("QARA_AI", "")
            .env(cli.imitated.path_variable, cli.program())
            // `agy` 가 남긴 것을 지울 때 이 컴퓨터의 진짜 홈 폴더를 건드리지 않게 한다.
            .env("HOME", cli.program().parent().unwrap())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        command
    }

    /// `scripts/dev-servers.sh stop` 처럼 끄고, 그때까지의 로그를 돌려준다.
    async fn stop(self) -> String {
        let id = self.server.id().unwrap().to_string();
        let kill = Command::new("kill").arg(id).status().await;
        assert!(kill.unwrap().success());
        let mut log = String::new();
        let (mut stdout, mut stderr) = (self.server.stdout.unwrap(), self.server.stderr.unwrap());
        stdout.read_to_string(&mut log).await.unwrap();
        stderr.read_to_string(&mut log).await.unwrap();
        log
    }
}

/// 지금 비어 있는 포트.
async fn free_port() -> u16 {
    let probe = TcpListener::bind("127.0.0.1:0").await.unwrap();
    probe.local_addr().unwrap().port()
}

#[tokio::test]
async fn stopping_the_server_ends_the_cli() {
    migrated_pool().await;
    let cli = hanging_cli();
    let running = Running::start(&cli).await;
    let account = Account::new(&running.base).await;
    let mut answer = account.send(Http::POST, "/ai/check", Value::Null).await;
    assert!(answer.chunk().await.unwrap().is_some());

    running.stop().await;

    wait_until_gone(&cli.answering_run()).await;
}

/// DB 의 모든 표에 있는 글.
async fn everything_in(pool: &PgPool) -> String {
    let dump =
        "SELECT query_to_xml('SELECT * FROM ' || quote_ident(tablename), true, false, '')::text
                FROM pg_tables WHERE schemaname = 'public'";
    let tables: Vec<String> = sqlx::query_scalar(dump).fetch_all(pool).await.unwrap();
    tables.concat()
}

#[tokio::test]
async fn keeps_nothing_about_the_login_of_the_cli() {
    for imitated in [&CLAUDE, &CODEX, &ANTIGRAVITY] {
        assert_keeps_no_login(imitated).await;
    }
}

/// 이 AI 를 고르고, 구독 연결의 상태와 연결 확인에서 화면이 받는 것.
async fn told_about(account: &Account, provider: &str) -> String {
    let chosen = json!({ "provider": provider });
    account.send(Http::PUT, "/ai/settings", chosen).await;
    let status = format!("/ai/cli/{provider}");
    let status = account.send(Http::GET, &status, Value::Null).await;
    let answer = account.send(Http::POST, "/ai/check", Value::Null).await;
    status.text().await.unwrap() + &answer.text().await.unwrap()
}

/// 이 CLI 로 상태를 보고 답을 받은 뒤, 화면과 DB 와 로그에 CLI 가 알려 준 계정이 없는지 본다.
async fn assert_keeps_no_login(imitated: &'static Imitated) {
    let pool = migrated_pool().await;
    let cli = TestCli::like(imitated);
    cli.set("error", "secret-on-stderr\n");
    let running = Running::start(&cli).await;
    let account = Account::new(&running.base).await;

    let told = told_about(&account, imitated.provider).await;

    assert!(told.contains("event: done"), "{told}");
    let kept = everything_in(&pool).await;
    assert!(kept.contains(&account.email));
    for text in [told, kept, running.stop().await] {
        for secret in ["secret@example.com", "secret-org", "secret-on-stderr"] {
            assert!(!text.contains(secret), "{secret} 이 남았다");
        }
    }
}
