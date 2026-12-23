use std::env;
use std::error::Error;
use std::io;
use std::net::Ipv4Addr;

use qara_server::ai::{AiOptions, ConnectionList, FakeAi, SecretKey, ServerEnv};
use qara_server::{MIGRATOR, MailSettings, Mailer, connect_pool, router};
use sqlx::PgPool;
use tokio::net::TcpListener;
use tokio::signal::ctrl_c;
use tokio::signal::unix::{SignalKind, signal};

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
    let server = axum::serve(listener, router(pool, mailer, ai_options()?));
    tokio::select! {
        served = server => Ok(served?),
        asked = asked_to_stop() => Ok(asked?),
    }
}

/// 끄라는 신호를 기다린다. 신호를 받지 않고 바로 죽으면, 실행 중인 CLI 가 사용량을 쓰며 남는다.
async fn asked_to_stop() -> io::Result<()> {
    let mut terminated = signal(SignalKind::terminate())?;
    tokio::select! {
        _ = terminated.recv() => Ok(()),
        interrupted = ctrl_c() => interrupted,
    }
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

/// AI 를 쓰는 방법. 가짜 AI 를 쓰려다 이름을 잘못 적은 채 실제 AI 를 부르지 않도록, 모르는 이름이면 켜지 않는다.
fn ai_options() -> Result<AiOptions, String> {
    let fake = match env::var("QARA_AI").unwrap_or_default().as_str() {
        "" => None,
        "fake" => Some(FakeAi::default()),
        other => return Err(format!("QARA_AI 는 비우거나 fake 로 둔다: {other}")),
    };
    Ok(AiOptions {
        secret_key: secret_key(),
        fake,
        connections: ConnectionList::on_server(&ServerEnv::of_this_process()),
    })
}

/// API 키를 암호화할 비밀 키. 쓸 수 없어도 서버는 켜지고, 키를 저장하려 할 때 화면이 할 일을 알린다.
fn secret_key() -> Option<SecretKey> {
    let secret_key = SecretKey::parse(&env::var("QARA_SECRET_KEY").unwrap_or_default());
    if secret_key.is_none() {
        eprintln!(
            "QARA_SECRET_KEY 가 없거나 모양이 틀려 API 키를 저장할 수 없다. 만드는 방법은 .env.example 에 있다"
        );
    }
    secret_key
}

/// 꼭 있어야 하는 환경 변수. 없으면 할 일을 알린다.
fn required(name: &str) -> Result<String, String> {
    env::var(name).map_err(|_| format!("{name} 이 없다. .env.example 을 .env 로 복사한다"))
}
