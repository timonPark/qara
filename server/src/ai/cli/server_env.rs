use std::collections::HashMap;
use std::env;
use std::ffi::{OsStr, OsString};
use std::sync::Arc;

/// 서버의 환경 변수. 비밀 키와 DB 주소도 있으므로 Debug 를 붙이지 않고, CLI 에 통째로 넘기지 않는다.
/// 기본값은 비어 있다. CLI 를 하나도 찾지 못하므로 아무 프로그램도 실행하지 않는다.
#[derive(Clone, Default)]
pub struct ServerEnv(Arc<HashMap<OsString, OsString>>);

impl ServerEnv {
    /// 이 변수들만 있는 환경.
    pub fn new<Name: Into<OsString>>(
        variables: impl IntoIterator<Item = (Name, OsString)>,
    ) -> Self {
        let variables = variables.into_iter();
        let variables = variables.map(|(name, value)| (name.into(), value));
        Self(Arc::new(variables.collect()))
    }

    /// 지금 이 서버의 환경.
    pub fn of_this_process() -> Self {
        Self::new(env::vars_os())
    }

    /// 이 이름의 값. 비어 있으면 없는 것으로 본다.
    pub fn get(&self, name: &str) -> Option<&OsStr> {
        let value = self.0.get(OsStr::new(name))?;
        (!value.is_empty()).then_some(value)
    }
}
