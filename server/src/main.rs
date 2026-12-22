use std::env;
use std::error::Error;
use std::net::Ipv4Addr;

use qara_server::{MIGRATOR, connect_pool, router};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // 위 폴더로 올라가며 .env 를 찾는다. 이미 있는 환경 변수는 덮어쓰지 않는다.
    dotenvy::dotenv().ok();
    let pool = connect_pool(&required("DATABASE_URL")?)?;

    match env::args().nth(1).as_deref() {
        None => {
            let port: u16 = required("SERVER_PORT")?.parse()?;
            // 데이터가 내 컴퓨터에만 있어야 하므로 127.0.0.1 에서만 받는다.
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
            println!("qara 서버: http://{}", listener.local_addr()?);
            axum::serve(listener, router(pool)).await?;
        }
        Some("migrate") => {
            MIGRATOR.run(&pool).await?;
            println!("마이그레이션을 적용했다");
        }
        Some(other) => return Err(format!("모르는 명령: {other}").into()),
    }
    Ok(())
}

fn required(name: &str) -> Result<String, String> {
    env::var(name).map_err(|_| format!("{name} 이 없다. .env.example 을 .env 로 복사한다"))
}
