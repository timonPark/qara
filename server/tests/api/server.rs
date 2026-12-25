use std::net::Ipv4Addr;

use axum::Router;
use qara_server::ai::AiOptions;
use qara_server::{MIGRATOR, MailSettings, Mailer, connect_pool, router};
use sqlx::PgPool;
use tokio::net::TcpListener;

use crate::inbox::{SENDER, SENDER_PASSWORD};

/// 비어 있는 포트로 서버를 띄우고 주소를 돌려준다. 메일 계정은 설정하지 않는다.
pub async fn start(pool: PgPool) -> String {
    start_with(pool, mail_settings("smtp://127.0.0.1:1", "", "")).await
}

/// 정해 준 메일 서버로 메일을 보내는 서버를 띄운다.
pub async fn start_with_mail(pool: PgPool, server_url: &str) -> String {
    start_with(pool, mail_settings(server_url, SENDER, SENDER_PASSWORD)).await
}

/// 메일 설정.
pub fn mail_settings(server_url: &str, address: &str, password: &str) -> MailSettings {
    MailSettings {
        server_url: server_url.to_owned(),
        address: address.to_owned(),
        password: password.to_owned(),
    }
}

/// 정해 준 메일 설정으로 서버를 띄운다.
pub async fn start_with(pool: PgPool, settings: MailSettings) -> String {
    serve(router(
        pool,
        Mailer::new(settings).unwrap(),
        AiOptions::default(),
    ))
    .await
}

/// 정해 준 AI 설정으로 서버를 띄운다.
pub async fn start_with_ai(pool: PgPool, ai: AiOptions) -> String {
    let mailer = Mailer::new(mail_settings("smtp://127.0.0.1:1", "", "")).unwrap();
    serve(router(pool, mailer, ai)).await
}

/// 비어 있는 포트에서 요청을 받고 주소를 돌려준다.
pub async fn serve(router: Router) -> String {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    format!("http://{address}")
}

/// 표를 모두 갖춘 테스트 DB.
pub async fn migrated_pool() -> PgPool {
    dotenvy::dotenv().ok();
    let url = std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL 이 없다");
    let pool = connect_pool(&url).unwrap();
    MIGRATOR.run(&pool).await.unwrap();
    pool
}

/// 연결할 수 없는 DB. 1번 포트에는 아무것도 없다.
pub fn unreachable_pool() -> PgPool {
    connect_pool("postgres://qara:qara@127.0.0.1:1/qara").unwrap()
}
