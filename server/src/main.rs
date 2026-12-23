use std::env;
use std::error::Error;
use std::net::Ipv4Addr;

use qara_server::{MIGRATOR, MailSettings, Mailer, connect_pool, router};
use sqlx::PgPool;
use tokio::net::TcpListener;

/// 하위 명령이 없으면 서버를 켠다.
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // 위 폴더로 올라가며 .env 를 찾는다. 이미 있는 환경 변수는 덮어쓰지 않는다.
    dotenvy::dotenv().ok();
    let pool = connect_pool(&required("DATABASE_URL")?)?;
    match env::args().nth(1).as_deref() {
        None => serve(pool).await,
        Some("migrate") => migrate(&pool).await,
        Some(other) => Err(format!("모르는 명령: {other}").into()),
    }
}

/// 요청을 받는다. 데이터가 내 컴퓨터에만 있어야 하므로 127.0.0.1 에서만 받는다.
async fn serve(pool: PgPool) -> Result<(), Box<dyn Error>> {
    let port: u16 = required("SERVER_PORT")?.parse()?;
    let mailer = Mailer::new(mail_settings())?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
    println!("qara 서버: http://{}", listener.local_addr()?);
    axum::serve(listener, router(pool, mailer)).await?;
    Ok(())
}

/// 아직 적용하지 않은 마이그레이션을 DB 에 적용한다.
async fn migrate(pool: &PgPool) -> Result<(), Box<dyn Error>> {
    MIGRATOR.run(pool).await?;
    println!("마이그레이션을 적용했다");
    Ok(())
}

/// 메일을 보낼 계정. 없어도 서버는 켜지고, 코드를 보내려 할 때 화면이 할 일을 알린다.
fn mail_settings() -> MailSettings {
    let read = |name: &str| env::var(name).unwrap_or_default();
    let server_url = env::var("MAIL_SERVER_URL")
        .ok()
        .filter(|url| !url.is_empty());
    MailSettings {
        server_url: server_url.unwrap_or_else(|| "smtps://smtp.gmail.com:465".to_owned()),
        address: read("MAIL_ADDRESS"),
        password: read("MAIL_APP_PASSWORD"),
    }
}

/// 꼭 있어야 하는 환경 변수. 없으면 할 일을 알린다.
fn required(name: &str) -> Result<String, String> {
    env::var(name).map_err(|_| format!("{name} 이 없다. .env.example 을 .env 로 복사한다"))
}
