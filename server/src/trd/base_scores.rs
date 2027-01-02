//! 기술마다의 점수. 값과 근거는 `docs/qara-tech-scores.md` 에 있고, 둘이 다르면 테스트 `trd_tables` 가 실패한다.
use serde::{Deserialize, Serialize};

/// 점수표로 계산하는 기준. 요구사항 충족과 익숙함은 점수표에 없다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TableCriterion {
    Speed,
    Maintenance,
    Scalability,
    SecurityCost,
}

impl TableCriterion {
    /// 네 기준. 문서의 점수표에 적힌 순서대로다.
    pub const ALL: [Self; 4] = [
        Self::Speed,
        Self::Maintenance,
        Self::Scalability,
        Self::SecurityCost,
    ];
}

/// 후보 하나의 점수. 1~5 이고 모든 기준은 5점이 좋은 쪽이다.
#[derive(Debug)]
pub struct CandidateScores {
    pub candidate: &'static str,
    pub speed: u8,
    pub maintenance: u8,
    pub scalability: u8,
    pub security_cost: u8,
}

impl CandidateScores {
    /// 만드는 속도, 관리 부담, 확장성, 보안과 비용의 순서로 적은 점수.
    const fn new(candidate: &'static str, scores: [u8; 4]) -> Self {
        let [speed, maintenance, scalability, security_cost] = scores;
        Self {
            candidate,
            speed,
            maintenance,
            scalability,
            security_cost,
        }
    }

    /// 이 기준의 점수.
    fn score(&self, criterion: TableCriterion) -> u8 {
        match criterion {
            TableCriterion::Speed => self.speed,
            TableCriterion::Maintenance => self.maintenance,
            TableCriterion::Scalability => self.scalability,
            TableCriterion::SecurityCost => self.security_cost,
        }
    }
}

/// 후보마다의 점수를 모은 표.
#[derive(Debug)]
pub struct ScoreTable(&'static [CandidateScores]);

impl ScoreTable {
    /// 이 점수들로 된 표.
    pub const fn new(scores: &'static [CandidateScores]) -> Self {
        Self(scores)
    }

    /// 이 후보의 이 기준 점수. 표에 없는 이름이면 없다.
    pub fn score_of(&self, candidate: &str, criterion: TableCriterion) -> Option<u8> {
        let found = self.0.iter().find(|one| one.candidate == candidate);
        found.map(|one| one.score(criterion))
    }

    /// 표에 있는 후보의 이름. 적힌 순서대로다.
    pub fn candidates(&self) -> impl Iterator<Item = &'static str> {
        self.0.iter().map(|one| one.candidate)
    }
}

/// 기본 점수표. PRD 5장의 후보 모두의 점수다.
pub const BASE_SCORES: ScoreTable = ScoreTable::new(&[
    CandidateScores::new("Java / Spring Boot", [4, 4, 3, 3]),
    CandidateScores::new("Kotlin / Spring Boot", [4, 4, 3, 3]),
    CandidateScores::new("TypeScript / NestJS", [3, 4, 3, 3]),
    CandidateScores::new("Python / FastAPI", [4, 4, 3, 3]),
    CandidateScores::new("Go / Gin", [3, 4, 4, 3]),
    CandidateScores::new("C# / ASP.NET Core", [4, 4, 3, 3]),
    CandidateScores::new("Rust / Axum", [2, 4, 4, 3]),
    CandidateScores::new("Elixir / Phoenix", [2, 2, 4, 3]),
    CandidateScores::new("Python / PySpark", [3, 3, 5, 3]),
    CandidateScores::new("React + Vite", [4, 4, 3, 3]),
    CandidateScores::new("Next.js", [5, 4, 3, 3]),
    CandidateScores::new("React Native", [3, 3, 3, 3]),
    CandidateScores::new("Flutter", [2, 2, 3, 3]),
    CandidateScores::new("SwiftUI", [3, 3, 3, 3]),
    CandidateScores::new("Jetpack Compose", [4, 4, 3, 3]),
    CandidateScores::new("PostgreSQL", [4, 3, 3, 3]),
    CandidateScores::new("MySQL", [4, 3, 3, 3]),
    CandidateScores::new("MariaDB", [4, 3, 3, 3]),
    CandidateScores::new("SQLite", [5, 5, 2, 3]),
    CandidateScores::new("SQL Server", [3, 2, 3, 3]),
    CandidateScores::new("Oracle", [4, 3, 3, 3]),
    CandidateScores::new("MongoDB", [4, 3, 3, 3]),
    CandidateScores::new("Supabase", [4, 2, 3, 3]),
    CandidateScores::new("Firestore", [3, 2, 3, 3]),
    CandidateScores::new("Redis", [4, 3, 3, 3]),
    CandidateScores::new("Valkey", [4, 3, 3, 3]),
    CandidateScores::new("Elasticsearch", [4, 3, 3, 3]),
    CandidateScores::new("OpenSearch", [4, 3, 3, 3]),
    CandidateScores::new("ClickHouse", [4, 3, 5, 3]),
    CandidateScores::new("S3 호환 저장소", [4, 3, 3, 3]),
    CandidateScores::new("Neo4j", [4, 3, 3, 3]),
    CandidateScores::new("BigQuery", [2, 2, 4, 3]),
    CandidateScores::new("Snowflake", [2, 2, 4, 3]),
    CandidateScores::new("Redshift", [2, 2, 4, 3]),
    CandidateScores::new("DuckDB", [5, 5, 2, 3]),
    CandidateScores::new("Kafka", [4, 3, 4, 3]),
    CandidateScores::new("Redpanda", [4, 3, 4, 3]),
    CandidateScores::new("Qdrant", [4, 3, 3, 3]),
    CandidateScores::new("Milvus", [4, 3, 3, 3]),
    CandidateScores::new("Pinecone", [2, 1, 3, 3]),
    CandidateScores::new("PostgreSQL의 pgvector", [4, 3, 3, 3]),
    CandidateScores::new("TimescaleDB", [4, 3, 4, 3]),
    CandidateScores::new("InfluxDB", [4, 3, 4, 3]),
]);
