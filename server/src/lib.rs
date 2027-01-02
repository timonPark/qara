mod accounts;
mod agreements;
pub mod ai;
mod api_error;
mod app_state;
mod conversation;
pub mod downloads;
mod email;
mod health;
mod instances;
mod mailer;
mod making;
pub mod notices;
pub mod ongoing;
mod password;
mod password_reset;
mod prompt_text;
mod reset_code;
mod secret_hash;
mod sessions;
pub mod stages;
pub mod trd;
mod versions;

use std::time::Duration;

use ai::{Ai, AiOptions};
use app_state::AppState;
use axum::Router;
use downloads::{Deliverable, Deliverables, all_deliverables};
pub use mailer::{MailSettings, Mailer};
use ongoing::OngoingTasks;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!();

/// 바로 연결하지 않는다. DB 가 꺼져 있어도 서버는 켜지고 `/health` 가 그 사실을 알린다.
pub fn connect_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .acquire_timeout(Duration::from_secs(2))
        .connect_lazy(database_url)
}

/// qara 의 모든 주소. 내려받을 수 있는 결과물은 qara 가 내주는 것 모두다.
pub fn router(pool: PgPool, mailer: Mailer, ai: AiOptions) -> Router {
    router_with_deliverables(pool, mailer, ai, all_deliverables())
}

/// 내려받을 결과물을 정해 기능별 모듈의 주소를 모은다.
pub fn router_with_deliverables(
    pool: PgPool,
    mailer: Mailer,
    ai: AiOptions,
    deliverables: Vec<Deliverable>,
) -> Router {
    let routes = module_routes(&ai);
    let ai = Ai::new(pool.clone(), ai);
    routes.with_state(AppState {
        pool,
        mailer,
        ai,
        ongoing: OngoingTasks::default(),
        deliverables: Deliverables::from(deliverables),
    })
}

/// 기능별 모듈의 주소.
fn module_routes(ai: &AiOptions) -> Router<AppState> {
    Router::new()
        .merge(health::routes())
        .merge(accounts::routes())
        .merge(agreements::routes())
        .merge(ai::routes(ai.fake.clone()))
        .merge(conversation::routes())
        .merge(downloads::routes())
        .merge(instances::routes())
        .merge(making::routes())
        .merge(password_reset::routes())
        .merge(trd::routes())
        .merge(versions::routes())
}
