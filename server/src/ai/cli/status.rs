use std::time::Duration;

use axum::extract::rejection::PathRejection;
use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use tokio::time::timeout;

use super::super::Ai;
use super::super::kinds::Provider;
use super::Cli;
use crate::api_error::ApiError;
use crate::app_state::AppState;
use crate::sessions::LoggedInAccount;

/// 상태를 묻는 명령 하나를 기다리는 시간. 보통 1초 안에 끝난다.
const STATUS_LIMIT: Duration = Duration::from_secs(5);

/// CLI 상태의 주소.
pub fn routes() -> Router<AppState> {
    Router::new().route("/ai/cli/{provider}", get(read_status))
}

/// CLI 가 쓸 준비가 됐는가. AI 에 요청을 보내지 않고 알아낸다.
#[derive(Serialize)]
pub struct CliStatus {
    installed: bool,
    /// 구독으로 로그인돼 있는가. 설치돼 있지 않거나 알 수 없으면 `null` 이다.
    logged_in: Option<bool>,
}

/// 이 AI 의 구독 연결이 쓰는 CLI 의 상태를 알린다.
async fn read_status(
    _: LoggedInAccount,
    State(ai): State<Ai>,
    provider: Result<Path<Provider>, PathRejection>,
) -> Result<Json<CliStatus>, ApiError> {
    let Path(provider) = provider?;
    let cli = ai.connections.cli_of(provider);
    let cli = cli.ok_or(ApiError::ConnectionNotListed)?;
    Ok(Json(cli.status().await))
}

impl Cli {
    /// 설치돼 있는지, 로그인돼 있는지 알아본다.
    async fn status(&self) -> CliStatus {
        let installed = self.is_installed().await;
        let logged_in = if installed {
            self.login_within_limit().await
        } else {
            None
        };
        CliStatus {
            installed,
            logged_in,
        }
    }

    /// 구독으로 로그인돼 있는가. 제때 알아내지 못하면 `None` 이다.
    async fn login_within_limit(&self) -> Option<bool> {
        let login = timeout(STATUS_LIMIT, self.is_logged_in()).await;
        login.ok()?.ok()?
    }

    /// 실행 파일이 있고 실제로 도는가.
    async fn is_installed(&self) -> bool {
        let version = timeout(STATUS_LIMIT, self.finish(&["--version"])).await;
        matches!(version, Ok(Ok(finished)) if finished.status.success())
    }
}
