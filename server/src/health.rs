use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use sqlx::PgPool;

use crate::app_state::AppState;

/// 살아 있는지. JSON 으로는 `"ok"` 와 `"down"` 이다.
#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Status {
    Ok,
    Down,
}

/// `GET /health` 의 답.
#[derive(Serialize)]
struct Health {
    server: Status,
    db: Status,
}

/// 연결 확인의 주소.
pub fn routes() -> Router<AppState> {
    Router::new().route("/health", get(health))
}

/// 서버와 DB 의 연결 상태를 알린다.
async fn health(State(pool): State<PgPool>) -> Json<Health> {
    Json(Health {
        server: Status::Ok,
        db: db_status(&pool).await,
    })
}

/// DB 에 가장 짧은 요청을 보내 답하는지 본다.
async fn db_status(pool: &PgPool) -> Status {
    match sqlx::query("SELECT 1").execute(pool).await {
        Ok(_) => Status::Ok,
        Err(error) => {
            eprintln!("DB 에 연결하지 못했다: {error}");
            Status::Down
        }
    }
}
