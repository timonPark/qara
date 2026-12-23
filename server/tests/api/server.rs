use std::net::Ipv4Addr;

use qara_server::{MIGRATOR, MailSettings, Mailer, connect_pool, router};
use sqlx::PgPool;
use tokio::net::TcpListener;

/// 비어 있는 포트로 서버를 띄우고 주소를 돌려준다. 메일 계정은 설정하지 않는다.
pub async fn start(pool: PgPool) -> String {
    start_with_mail(pool, String::new(), "").await
}

/// 정해 준 메일 서버로 메일을 보내는 서버를 띄운다.
pub async fn start_with_mail(pool: PgPool, server_url: String, address: &str) -> String {
    let settings = MailSettings {
        server_url,
        address: address.to_owned(),
        password: String::new(),
    };
    let mailer = Mailer::new(settings).unwrap();
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router(pool, mailer)).await.unwrap() });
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
