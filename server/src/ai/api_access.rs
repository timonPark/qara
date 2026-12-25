/// API 연결 부품이 부를 수 있는 곳. 회사의 주소는 이것을 거쳐야만 부를 주소가 된다.
#[derive(Clone, Default)]
pub enum ApiAccess {
    /// 아무 데도 부르지 못한다. 테스트가 실수로 실제 AI 를 부르지 않게 하는 처음 값이다.
    #[default]
    Blocked,
    /// 실제 AI 회사. 요금이 든다. 켜 둔 서버만 고른다.
    Real,
    /// 모든 회사 대신, 이 컴퓨터의 이 포트에 있는 테스트용 서버.
    TestServer(u16),
}

impl ApiAccess {
    /// 이 컴퓨터의 테스트용 서버. `http://127.0.0.1:<포트>` 만 받는다. 키가 밖으로 나가지 않게 하기 위해서다.
    pub fn test_server(url: &str) -> Option<Self> {
        let port: u16 = url.strip_prefix("http://127.0.0.1:")?.parse().ok()?;
        Some(Self::TestServer(port))
    }

    /// 이 회사의 주소를 부를 때 실제로 쓸 주소. 막혀 있으면 요청을 만들지 않고 panic 한다.
    pub(super) fn url(&self, origin: &str, path: &str) -> String {
        match self {
            Self::Blocked => panic!("테스트가 실제 AI 회사를 부르려 했다: {origin}"),
            Self::Real => format!("{origin}{path}"),
            Self::TestServer(port) => format!("http://127.0.0.1:{port}{path}"),
        }
    }
}
