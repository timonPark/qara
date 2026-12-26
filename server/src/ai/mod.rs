//! AI 를 고르고 연결하고 부른다.
mod adapter;
mod answer;
mod antigravity;
mod api_key;
mod ask;
mod check;
mod claude_code;
mod cli;
mod codex;
mod connection_list;
mod connections;
mod failure;
mod fake;
mod fake_routes;
mod kinds;
mod levels;
mod secret_key;
mod settings;
mod store;

use axum::Router;
use sqlx::PgPool;

pub use adapter::{Adapter, AdapterRequest, ConnectionValues, Signal, SignalLimits, Signals};
pub use answer::{Answer, AnswerPart, failed_answer};
pub use antigravity::ANTIGRAVITY;
pub use api_key::ApiKey;
pub use claude_code::CLAUDE_CODE;
pub use cli::{Cli, CliAdapter, CliSpec, ServerEnv};
pub use codex::CODEX;
pub use connection_list::{ConnectionList, ListedConnection};
pub use failure::{Failure, FailureDetail, FailureKind};
pub use fake::{CallRecord, FakeAi, Script};
pub use kinds::{Level, Method, Provider, Stage};
pub use secret_key::SecretKey;

use crate::app_state::AppState;

/// 서버를 켤 때 정하는 것.
#[derive(Default)]
pub struct AiOptions {
    pub connections: ConnectionList,
    /// 없으면 API 키를 저장하지 못한다. 서버는 켜진다.
    pub secret_key: Option<SecretKey>,
    /// 있으면 연결 목록의 모든 연결 부품을 대신한다. 실제 AI 를 부르지 않는다.
    pub fake: Option<FakeAi>,
}

/// 요청을 처리하며 쓰는 AI.
#[derive(Clone)]
pub struct Ai {
    pool: PgPool,
    connections: ConnectionList,
    secret_key: Option<SecretKey>,
}

impl Ai {
    /// 이 DB 의 설정을 쓰는 AI.
    pub fn new(pool: PgPool, options: AiOptions) -> Self {
        let connections = match options.fake {
            Some(fake) => options.connections.with_adapter(&fake.into_adapter()),
            None => options.connections,
        };
        Self {
            pool,
            connections,
            secret_key: options.secret_key,
        }
    }
}

/// AI 의 주소. 가짜 AI 를 쓸 때만 그것을 다루는 주소도 있다.
pub fn routes(fake: Option<FakeAi>) -> Router<AppState> {
    let routes = settings::routes()
        .merge(connections::routes())
        .merge(check::routes())
        .merge(cli::routes())
        .merge(levels::routes());
    match fake {
        Some(fake) => routes.merge(fake_routes::routes(fake)),
        None => routes,
    }
}
