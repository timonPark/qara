mod accounts;
mod api_error;
mod email;
mod health;
mod password;
mod recovery_code;
mod secret_hash;
mod sessions;

use std::time::Duration;

use axum::Router;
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
pub fn router(pool: PgPool) -> Router {
    Router::new()
        .merge(health::routes())
        .merge(accounts::routes())
        .with_state(pool)
}
