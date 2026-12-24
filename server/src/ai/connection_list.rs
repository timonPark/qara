use std::sync::Arc;

use serde::Serialize;

use super::adapter::Adapter;
use super::antigravity::ANTIGRAVITY;
use super::claude_code::CLAUDE_CODE;
use super::cli::{Cli, CliAdapter, ServerEnv};
use super::codex::CODEX;
use super::kinds::{Method, Provider};

/// 고를 수 있는 AI 종류와 연결 방식의 쌍 하나.
#[derive(Clone)]
pub struct ListedConnection {
    pub provider: Provider,
    pub method: Method,
    /// 답변 수준이 이 연결에서 통하는가. 근거는 `docs/qara-ai-connection.md` 4.1 에 있다.
    pub supports_level: bool,
    /// 실제로 부르는 연결 부품. 아직 만들지 않았으면 없다.
    pub adapter: Option<Arc<dyn Adapter>>,
    /// 구독 연결이 실행하는 CLI. 화면이 설치와 로그인을 안내하는 데 쓴다. 가짜 AI 를 써도 그대로다.
    pub cli: Option<Cli>,
}

/// 연결 목록. 설정 화면에는 여기에 있는 것만 나오고, 연결을 더하는 이슈는 자기 줄만 더한다.
#[derive(Clone)]
pub struct ConnectionList(Arc<[ListedConnection]>);

/// 고를 수 있는 AI 하나.
#[derive(Serialize)]
pub struct AvailableProvider {
    provider: Provider,
    /// 저장한 연결이 없을 때 골라져 있을 것이 맨 앞이다.
    methods: Vec<AvailableMethod>,
}

/// 그 AI 에서 고를 수 있는 연결 방식 하나.
#[derive(Serialize)]
struct AvailableMethod {
    method: Method,
    supports_level: bool,
}

/// 이 CLI 를 실행하는 구독 연결의 줄.
fn subscription(provider: Provider, cli: Cli) -> ListedConnection {
    ListedConnection {
        provider,
        method: Method::Subscription,
        supports_level: true,
        adapter: Some(Arc::new(CliAdapter::new(cli.clone()))),
        cli: Some(cli),
    }
}

impl ConnectionList {
    /// 환경 변수가 이것인 서버에서 qara 가 연결할 수 있는 모든 것. 연결 부품은 그것을 만드는 이슈가 채운다.
    pub fn on_server(env: &ServerEnv) -> Self {
        let claude_api = ListedConnection {
            provider: Provider::Claude,
            method: Method::Api,
            supports_level: true,
            adapter: None,
            cli: None,
        };
        Self::new(vec![
            subscription(Provider::Claude, Cli::new(&CLAUDE_CODE, env)),
            claude_api,
            subscription(Provider::Openai, Cli::new(&CODEX, env)),
            subscription(Provider::Gemini, Cli::new(&ANTIGRAVITY, env)),
        ])
    }

    /// 이 줄들로 된 목록. AI 종류는 준 순서대로 나온다.
    pub fn new(connections: Vec<ListedConnection>) -> Self {
        Self(connections.into())
    }

    /// 모든 줄의 연결 부품을 이것으로 바꾼 목록.
    pub fn with_adapter(&self, adapter: &Arc<dyn Adapter>) -> Self {
        let replace = |line: &ListedConnection| ListedConnection {
            adapter: Some(Arc::clone(adapter)),
            ..line.clone()
        };
        Self(self.0.iter().map(replace).collect())
    }

    /// 이 AI 로 연결하는 줄이 있는가.
    pub fn has_provider(&self, provider: Provider) -> bool {
        self.0.iter().any(|line| line.provider == provider)
    }

    /// 이 AI 를 이 방식으로 연결하는 줄.
    pub fn find(&self, provider: Provider, method: Method) -> Option<&ListedConnection> {
        let is_it = |line: &&ListedConnection| line.provider == provider && line.method == method;
        self.0.iter().find(is_it)
    }

    /// 이 AI 의 구독 연결이 실행하는 CLI.
    pub fn cli_of(&self, provider: Provider) -> Option<&Cli> {
        self.find(provider, Method::Subscription)?.cli.as_ref()
    }

    /// 저장한 연결이 없는 AI 에 골라져 있는 연결 방식.
    pub fn first_method(&self, provider: Provider) -> Option<Method> {
        self.lines_of(provider).map(|line| line.method).next()
    }

    /// 화면에 보일 모양으로 AI 종류마다 묶는다.
    pub fn available(&self) -> Vec<AvailableProvider> {
        let is_first = |index: &usize| {
            let provider = self.0[*index].provider;
            self.0[..*index]
                .iter()
                .all(|line| line.provider != provider)
        };
        let providers = (0..self.0.len()).filter(is_first);
        providers
            .map(|index| self.available_provider(self.0[index].provider))
            .collect()
    }

    /// 이 AI 의 줄들. 저장한 연결이 없으면 맨 앞의 방식이 골라진 것으로 본다. 구독이 있으면 구독이다.
    fn lines_of(&self, provider: Provider) -> impl Iterator<Item = &ListedConnection> {
        let is_subscription = |line: &&ListedConnection| line.method == Method::Subscription;
        let lines = || self.0.iter().filter(move |line| line.provider == provider);
        let others = lines().filter(move |line| !is_subscription(line));
        lines().filter(is_subscription).chain(others)
    }

    /// 이 AI 에서 고를 수 있는 연결 방식들.
    fn available_provider(&self, provider: Provider) -> AvailableProvider {
        let methods = self.lines_of(provider).map(|line| AvailableMethod {
            method: line.method,
            supports_level: line.supports_level,
        });
        let methods = methods.collect();
        AvailableProvider { provider, methods }
    }
}

impl Default for ConnectionList {
    /// 환경 변수가 하나도 없는 서버의 목록. CLI 를 찾지 못하므로 테스트가 실제 CLI 를 실행하지 않는다.
    fn default() -> Self {
        Self::on_server(&ServerEnv::default())
    }
}
