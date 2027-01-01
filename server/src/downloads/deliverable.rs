use std::sync::Arc;

use futures_util::future::BoxFuture;
use sqlx::PgConnection;

use crate::ai::Stage;
use crate::api_error::ApiError;
use crate::versions::latest_body;

/// 내용을 내주는 처리. 인스턴스 번호를 받아, 저장된 그대로 돌려준다.
type Content = for<'a> fn(&'a mut PgConnection, i64) -> BoxFuture<'a, Result<String, ApiError>>;

/// 내려받을 수 있는 결과물 하나.
pub struct Deliverable {
    /// 주소에 적는 이름.
    pub name: &'static str,
    /// 확정돼 있어야 내주는 단계.
    pub confirmed: Stage,
    /// 파일 이름에서 인스턴스 이름의 뒷부분.
    pub suffix: &'static str,
    /// 점을 뺀 확장자.
    pub extension: &'static str,
    /// `Content-Type` 의 값.
    pub content_type: &'static str,
    pub content: Content,
}

/// 내려받을 수 있는 결과물 모두.
#[derive(Clone)]
pub struct Deliverables(Arc<[Deliverable]>);

impl Deliverables {
    /// 이 이름의 결과물. 등록하지 않았으면 없다.
    pub fn named(&self, name: &str) -> Option<&Deliverable> {
        self.0.iter().find(|deliverable| deliverable.name == name)
    }
}

impl From<Vec<Deliverable>> for Deliverables {
    fn from(all: Vec<Deliverable>) -> Self {
        Self(all.into())
    }
}

/// 프로토타입의 최신 버전.
const PROTOTYPE: Deliverable = Deliverable {
    name: "prototype",
    // PRD 까지 확정해야 둘을 함께 내준다.
    confirmed: Stage::Prd,
    suffix: "프로토타입",
    extension: "html",
    content_type: "text/html; charset=utf-8",
    content: |connection, instance_id| {
        Box::pin(latest_body(connection, instance_id, Stage::Prototype))
    },
};

/// PRD 의 최신 버전.
const PRD: Deliverable = Deliverable {
    name: "prd",
    confirmed: Stage::Prd,
    suffix: "PRD",
    extension: "md",
    content_type: "text/markdown; charset=utf-8",
    content: |connection, instance_id| Box::pin(latest_body(connection, instance_id, Stage::Prd)),
};

/// qara 가 내주는 결과물들. 결과물을 만드는 이슈가 자기 것을 넣는다.
pub fn all_deliverables() -> Vec<Deliverable> {
    vec![PROTOTYPE, PRD]
}
