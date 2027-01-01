use std::cell::RefCell;
use std::net::Ipv4Addr;
use std::time::Duration;

use axum::Router;
use qara_server::ai::AiOptions;
use qara_server::downloads::Deliverable;
use qara_server::{MIGRATOR, MailSettings, Mailer, connect_pool, router, router_with_deliverables};
use sqlx::PgPool;
use tokio::net::TcpListener;
use tokio::runtime::{Handle, Id};
use tokio::sync::{Semaphore, SemaphorePermit};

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

/// 내려받을 결과물을 이렇게 등록한 서버를 띄운다.
pub async fn start_with_deliverables(pool: PgPool, deliverables: Vec<Deliverable>) -> String {
    let mailer = Mailer::new(mail_settings("smtp://127.0.0.1:1", "", "")).unwrap();
    let router = router_with_deliverables(pool, mailer, AiOptions::default(), deliverables);
    serve(router).await
}

/// 비어 있는 포트에서 요청을 받고 주소를 돌려준다.
async fn serve(router: Router) -> String {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    format!("http://{address}")
}

/// 테스트의 풀이 쉬는 연결을 쥐고 있는 시간. 더 짧으면 도중에 다시 연결하느라 요청의 순서를 보는 테스트가 흔들린다.
const IDLE_LIMIT: Duration = Duration::from_secs(1);

/// 테스트의 풀 하나가 여는 연결의 수. 동시에 온 요청을 보는 테스트가 있어 하나로 줄이지 않는다.
const MOST_CONNECTIONS: u32 = 4;

/// 한 번에 도는 테스트 가운데 DB 를 쓸 수 있는 자리.
/// 모든 작업 폴더가 연결 한도 100 인 DB 하나를 함께 쓰므로, 넷이 동시에 돌려도 모자라지 않게 정했다.
static SEATS: Semaphore = Semaphore::const_new(7);

/// DB 를 쓰는 테스트 하나. 테스트의 스레드가 끝나면 자리를 비운다.
struct DbTest {
    runtime: Id,
    pool: PgPool,
    _seat: SemaphorePermit<'static>,
}

thread_local! {
    /// 이 스레드에서 마지막으로 DB 를 쓴 테스트.
    static LAST_TEST: RefCell<Option<DbTest>> = const { RefCell::new(None) };
}

/// 표를 모두 갖춘 테스트 DB. 한 테스트 안에서는 같은 풀을 나눠 쓴다.
pub async fn migrated_pool() -> PgPool {
    let runtime = Handle::current().id();
    // 앞선 테스트의 것이면 여기서 버려, 그 자리를 비운 뒤에 기다린다.
    let current = LAST_TEST.take().filter(|test| test.runtime == runtime);
    let test = match current {
        Some(test) => test,
        None => DbTest::start(runtime).await,
    };
    let pool = test.pool.clone();
    LAST_TEST.set(Some(test));
    pool
}

impl DbTest {
    /// 자리가 날 때까지 기다린 뒤, 표를 모두 갖춘 DB 의 풀을 만든다.
    async fn start(runtime: Id) -> Self {
        let _seat = SEATS.acquire().await.unwrap();
        let pool = small_pool();
        MIGRATOR.run(&pool).await.unwrap();
        Self {
            runtime,
            pool,
            _seat,
        }
    }
}

/// 앱의 풀과 같되 연결을 적게 열고, 쉬는 연결을 곧 닫는 풀.
fn small_pool() -> PgPool {
    dotenvy::dotenv().ok();
    let url = std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL 이 없다");
    let app_pool = connect_pool(&url).unwrap();
    let options = app_pool.options().clone().idle_timeout(IDLE_LIMIT);
    options
        .max_connections(MOST_CONNECTIONS)
        .connect_lazy_with(app_pool.connect_options().as_ref().clone())
}

/// 연결할 수 없는 DB. 1번 포트에는 아무것도 없다.
pub fn unreachable_pool() -> PgPool {
    connect_pool("postgres://qara:qara@127.0.0.1:1/qara").unwrap()
}
