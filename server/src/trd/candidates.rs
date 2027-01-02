/// 기술이 구성에서 들어가는 자리.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seat {
    Server,
    Screen,
    Mobile,
    BaseStorage,
    ExtraStorage,
}

/// 추천할 수 있는 기술 하나.
#[derive(Debug)]
pub struct Candidate {
    /// `docs/qara-PRD.md` 5장에 적힌 이름 그대로다. 점수표와 계열의 표도 이 이름으로 찾는다.
    pub name: &'static str,
    pub seat: Seat,
    /// 어울리는 서비스나 고르는 때.
    pub fits: &'static str,
    /// 모바일 운영체제의 기술로 바로 만드는 것인가.
    pub native: bool,
    /// 본문에 이 기술이 적혀 있는지 찾는 말.
    pub search_word: &'static str,
}

impl Candidate {
    /// 이 자리의 기술. 본문에서는 이름으로 찾는다.
    const fn new(name: &'static str, seat: Seat, fits: &'static str) -> Self {
        Self {
            name,
            seat,
            fits,
            native: false,
            search_word: name,
        }
    }

    /// 본문에 이름 전체가 적히지 않는 기술을 찾는 말.
    const fn found_by(self, search_word: &'static str) -> Self {
        Self {
            search_word,
            ..self
        }
    }
}

/// 서버 기술.
const fn server(name: &'static str, fits: &'static str) -> Candidate {
    Candidate::new(name, Seat::Server, fits)
}

/// 화면 기술.
const fn screen(name: &'static str, fits: &'static str) -> Candidate {
    Candidate::new(name, Seat::Screen, fits)
}

/// 모바일 기술.
const fn mobile(name: &'static str, fits: &'static str) -> Candidate {
    Candidate::new(name, Seat::Mobile, fits)
}

/// 모바일 운영체제의 기술로 바로 만드는 모바일 기술.
const fn native(name: &'static str, fits: &'static str) -> Candidate {
    Candidate {
        native: true,
        ..mobile(name, fits)
    }
}

/// 기본 저장소.
const fn base_storage(name: &'static str, fits: &'static str) -> Candidate {
    Candidate::new(name, Seat::BaseStorage, fits)
}

/// 추가 저장소.
const fn extra_storage(name: &'static str, fits: &'static str) -> Candidate {
    Candidate::new(name, Seat::ExtraStorage, fits)
}

/// 네이티브 기술을 고르는 때.
const NATIVE_FITS: &str =
    "위젯, 워치, 백그라운드 동작, 블루투스 기기, 실시간 영상, 새 OS 기능이 앱의 핵심일 때";

/// 추천 후보. PRD 5장의 순서다.
pub static CANDIDATES: [Candidate; 43] = [
    server("Java / Spring Boot", "결재, 정산, 재고, 인사, 금융").found_by("Spring Boot"),
    server(
        "Kotlin / Spring Boot",
        "새로 만드는 쇼핑몰, 예약과 결제, Android 앱의 서버",
    )
    .found_by("Kotlin"),
    server(
        "TypeScript / NestJS",
        "스타트업 서비스, 구독형 도구, 커뮤니티, 관리자",
    )
    .found_by("NestJS"),
    server(
        "Python / FastAPI",
        "AI 챗봇, 문서 검색과 요약, 추천, 이미지 분석",
    )
    .found_by("FastAPI"),
    server("Go / Gin", "중계 서버, 알림 발송, 로그 수집, 인프라 도구").found_by("Gin"),
    server(
        "C# / ASP.NET Core",
        "Microsoft 365 연동, 사내 포털, 공장 설비",
    )
    .found_by("ASP.NET Core"),
    server("Rust / Axum", "시세, 광고 입찰, 검색 엔진").found_by("Axum"),
    server("Elixir / Phoenix", "메신저, 공동 편집, 실시간 현황판, 경매").found_by("Phoenix"),
    server(
        "Python / PySpark",
        "대량 집계, AI 학습 데이터. 위 기술에 더해서만 쓴다",
    )
    .found_by("PySpark"),
    screen(
        "React + Vite",
        "로그인해서 쓰는 업무 도구, 관리자, 대시보드",
    )
    .found_by("Vite"),
    screen(
        "Next.js",
        "검색에 나와야 하거나 화면과 서버를 한 번에 만들 때. 작은 서비스는 서버를 따로 두지 않는다. 다만 서버를 완전히 대신하지는 못한다",
    ),
    mobile("React Native", "웹도 React로 만들 때"),
    mobile("Flutter", "모바일 앱이 중심일 때"),
    native("SwiftUI", NATIVE_FITS),
    native("Jetpack Compose", NATIVE_FITS),
    base_storage("PostgreSQL", "특별한 이유가 없을 때"),
    base_storage("MySQL", "이미 쓰고 있거나 익숙할 때"),
    base_storage("MariaDB", "이미 쓰고 있거나 익숙할 때"),
    base_storage(
        "SQLite",
        "내 컴퓨터나 모바일 안에서 쓰거나, 방문이 많지 않은 웹사이트일 때",
    ),
    base_storage("SQL Server", "Microsoft 환경일 때"),
    base_storage("Oracle", "회사에서 이미 쓰고 있을 때"),
    base_storage("MongoDB", "데이터 모양이 제각각일 때"),
    base_storage("Supabase", "서버를 따로 만들지 않을 때"),
    base_storage("Firestore", "서버를 따로 만들지 않을 때"),
    extra_storage("Redis", "빠른 임시 저장"),
    extra_storage("Valkey", "빠른 임시 저장"),
    extra_storage("Elasticsearch", "본문 검색"),
    extra_storage("OpenSearch", "본문 검색"),
    extra_storage("ClickHouse", "대량 집계"),
    extra_storage("S3 호환 저장소", "사진과 파일").found_by("S3"),
    extra_storage("Neo4j", "관계 탐색"),
    extra_storage("BigQuery", "데이터 창고"),
    extra_storage("Snowflake", "데이터 창고"),
    extra_storage("Redshift", "데이터 창고"),
    extra_storage("DuckDB", "로컬에서 데이터 창고를 대신할 때"),
    extra_storage("Kafka", "서비스 사이의 데이터 전달"),
    extra_storage("Redpanda", "서비스 사이의 데이터 전달"),
    extra_storage("Qdrant", "AI 문서 검색"),
    extra_storage("Milvus", "AI 문서 검색"),
    extra_storage("Pinecone", "AI 문서 검색"),
    extra_storage(
        "PostgreSQL의 pgvector",
        "AI 문서 검색. 다른 데이터와 함께 PostgreSQL에 두려고 할 때",
    )
    .found_by("pgvector"),
    extra_storage("TimescaleDB", "시간순 측정값"),
    extra_storage("InfluxDB", "시간순 측정값"),
];

/// 이름이 이것인 후보.
pub fn candidate_named(name: &str) -> Option<&'static Candidate> {
    CANDIDATES.iter().find(|one| one.name == name)
}

#[cfg(test)]
mod tests {
    use super::{CANDIDATES, Seat};

    /// 제품의 요구사항. 5장에 추천 후보가 있다.
    const PRD: &str = include_str!("../../../docs/qara-PRD.md");

    /// PRD 에서 이 제목 바로 아래에 있는 표의 첫 칸들. 표의 머리글은 뺀다.
    fn names_under(title: &str) -> Vec<&'static str> {
        let (_, after) = PRD.split_once(title).unwrap();
        let rows = after.trim_start().lines().skip(2);
        let rows = rows.take_while(|line| line.starts_with('|'));
        rows.map(|row| row.split('|').nth(1).unwrap().trim())
            .collect()
    }

    #[test]
    fn has_every_technology_of_the_prd_under_the_same_name_and_no_other() {
        let titles = ["\n**서버**\n", "\n**화면과 모바일**\n", "\n**저장소**\n"];
        let written: Vec<&str> = titles.into_iter().flat_map(names_under).collect();

        let names: Vec<&str> = CANDIDATES.iter().map(|one| one.name).collect();

        assert_eq!(names, written);
        assert_eq!(names.len(), 43);
    }

    /// PRD 5장에서 이 자리의 기술을 고르는 표들.
    fn tables_of(seat: Seat) -> &'static str {
        let (from, to) = match seat {
            Seat::Server => ("### 5.1", "### 5.2"),
            Seat::Screen | Seat::Mobile => ("### 5.2", "### 5.3"),
            Seat::BaseStorage => ("### 5.3", "추가 저장소는"),
            Seat::ExtraStorage => ("추가 저장소는", "### 5.4"),
        };
        let after = PRD.split_once(from).unwrap().1;
        after.split_once(to).unwrap().0
    }

    #[test]
    fn every_technology_sits_where_the_prd_puts_it() {
        for one in &CANDIDATES {
            assert!(tables_of(one.seat).contains(one.name), "{one:?}");
            assert!(one.name.contains(one.search_word), "{one:?}");
        }
        let count = |seat| CANDIDATES.iter().filter(|one| one.seat == seat).count();
        let counts = [
            Seat::Server,
            Seat::Screen,
            Seat::Mobile,
            Seat::BaseStorage,
            Seat::ExtraStorage,
        ]
        .map(count);
        assert_eq!(counts, [9, 2, 4, 9, 19]);
    }
}
