//! 구독 연결이 쓰는, 내 컴퓨터에 설치된 AI 회사의 공식 CLI.
mod adapter;
mod answer;
mod execution;
mod process_group;
mod program;
mod run;
mod server_env;
mod status;
mod task;

use std::ffi::OsStr;

use super::adapter::{AdapterRequest, SignalLimits, Signals};
pub use adapter::CliAdapter;
pub use answer::AnswerReader;
pub use run::Finished;
pub use server_env::ServerEnv;
pub use status::routes;
pub use task::{Cleanup, Task};

/// 모든 CLI 에 넘기는 서버의 환경 변수. macOS 에서는 `USER` 가 없으면 로그인을 찾지 못한다.
/// 여기와 `CliSpec` 에 없는 것은 넘기지 않는다. API 키가 넘어가면 구독 대신 요금이 나온다.
const SHARED_VARIABLES: &[&str] = &["PATH", "HOME", "USER", "LANG", "LC_ALL", "TMPDIR"];

/// CLI 마다 다른 것. 근거는 `docs/qara-ai-connection.md` 1절에 있다.
pub struct CliSpec {
    /// 실행 파일의 이름.
    pub name: &'static str,
    /// 실행 파일의 경로를 따로 정하는 `.env` 의 변수.
    pub path_variable: &'static str,
    /// `SHARED_VARIABLES` 에 더해 서버의 환경에서 넘기는 변수.
    pub passed_variables: &'static [&'static str],
    /// qara 가 값을 정해 넣는 변수.
    pub fixed_variables: &'static [(&'static str, &'static str)],
    /// 로그인돼 있는지 AI 에 요청하지 않고 알아보는 인자.
    pub login_check: &'static [&'static str],
    /// 그 결과로 본, 구독으로 로그인돼 있는가. 알 수 없으면 `None` 이다.
    pub is_logged_in: fn(&Finished) -> Option<bool>,
    /// 답을 기다리는 한도 시간.
    pub limits: SignalLimits,
    /// 이 CLI 로 요청 하나를 보낸다.
    pub ask: fn(&Cli, AdapterRequest) -> Signals,
}

/// 이 서버에서 쓰는 CLI 하나.
#[derive(Clone)]
pub struct Cli {
    spec: &'static CliSpec,
    env: ServerEnv,
}

impl Cli {
    /// 환경 변수가 이것인 서버에서 쓰는 CLI.
    pub fn new(spec: &'static CliSpec, env: &ServerEnv) -> Self {
        let env = env.clone();
        Self { spec, env }
    }

    /// CLI 가 쓰는 홈 폴더.
    pub fn home(&self) -> Option<&OsStr> {
        self.env.get("HOME")
    }

    /// CLI 에 넘길 환경 변수 전체.
    fn variables(&self) -> impl Iterator<Item = (&'static str, &OsStr)> {
        let names = SHARED_VARIABLES.iter().chain(self.spec.passed_variables);
        let passed = names.filter_map(|name| Some((*name, self.env.get(name)?)));
        let fixed = self.spec.fixed_variables.iter();
        passed.chain(fixed.map(|(name, value)| (*name, OsStr::new(*value))))
    }
}
