mod accounts;
mod agreements;
pub mod ai;
mod api_error;
mod app_state;
mod conversation;
mod email;
mod health;
mod instances;
mod mailer;
pub mod notices;
mod password;
mod password_reset;
mod prompt_text;
mod reset_code;
mod secret_hash;
mod sessions;
pub mod stages;
mod versions;

use std::time::Duration;

use ai::{Ai, AiOptions};
use app_state::AppState;
use axum::Router;
pub use mailer::{MailSettings, Mailer};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!();

/// 바로 연결하지 않는다. DB 가 꺼져 있어도 서버는 켜지고 `/health` 가 그 사실을 알린다.
pub fn connect_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .acquire_timeout(Duration::from_secs(2))
        .connect_lazy(database_url)
}

/// 기능별 모듈의 주소를 모은다.
pub fn router(pool: PgPool, mailer: Mailer, ai: AiOptions) -> Router {
    let ai_routes = ai::routes(ai.fake.clone());
    let ai = Ai::new(pool.clone(), ai);
    Router::new()
        .merge(health::routes())
        .merge(accounts::routes())
        .merge(agreements::routes())
        .merge(ai_routes)
        .merge(conversation::routes())
        .merge(instances::routes())
        .merge(password_reset::routes())
        .merge(versions::routes())
        .with_state(AppState {
            pool,
            mailer,
            ai,
            making: versions::MakingStages::default(),
        })
}
