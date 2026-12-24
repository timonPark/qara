use super::super::adapter::{Adapter, AdapterRequest, SignalLimits, Signals};
use super::Cli;

/// 구독 연결의 연결 부품. CLI 마다 다른 것은 `CliSpec` 에 있다.
pub struct CliAdapter {
    cli: Cli,
    limits: SignalLimits,
}

impl CliAdapter {
    /// 이 CLI 를 실행하는 연결 부품.
    pub fn new(cli: Cli) -> Self {
        let limits = cli.spec.limits;
        Self { cli, limits }
    }

    /// 한도 시간만 바꾼 연결 부품. 테스트가 몇 분을 기다리지 않게 한다.
    pub fn with_limits(self, limits: SignalLimits) -> Self {
        Self { limits, ..self }
    }
}

impl Adapter for CliAdapter {
    fn limits(&self) -> SignalLimits {
        self.limits
    }

    fn call(&self, request: AdapterRequest) -> Signals {
        (self.cli.spec.ask)(&self.cli, request)
    }
}
