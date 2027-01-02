//! 어느 후보끼리 같은 계열인가. 값과 근거는 `docs/qara-tech-scores.md` 에 있고, 둘이 다르면 테스트 `trd_tables` 가 실패한다.

/// 계열 하나. 같은 프로그래밍 언어를 쓰거나 서로 호환되는 저장소인 후보들이다.
#[derive(Debug, PartialEq, Eq)]
pub struct Family {
    pub name: &'static str,
    pub candidates: &'static [&'static str],
}

/// 계열을 모은 표.
#[derive(Debug)]
pub struct FamilyTable(&'static [Family]);

impl FamilyTable {
    /// 이 계열들로 된 표.
    pub const fn new(families: &'static [Family]) -> Self {
        Self(families)
    }

    /// 이 후보가 든 계열의 이름. 계열이 없는 후보이거나 표에 없는 이름이면 없다.
    pub fn family_of(&self, candidate: &str) -> Option<&'static str> {
        let found = self
            .0
            .iter()
            .find(|one| one.candidates.contains(&candidate));
        found.map(|one| one.name)
    }

    /// 표에 있는 계열. 적힌 순서대로다.
    pub fn families(&self) -> impl Iterator<Item = &'static Family> {
        self.0.iter()
    }
}

/// 계열의 표. 여기에 없는 후보는 계열이 없다.
pub const FAMILIES: FamilyTable = FamilyTable::new(&[
    Family {
        name: "TypeScript",
        candidates: &[
            "TypeScript / NestJS",
            "React + Vite",
            "Next.js",
            "React Native",
        ],
    },
    Family {
        name: "Python",
        candidates: &["Python / FastAPI", "Python / PySpark"],
    },
    Family {
        name: "Kotlin",
        candidates: &["Kotlin / Spring Boot", "Jetpack Compose"],
    },
    Family {
        name: "PostgreSQL",
        candidates: &["PostgreSQL", "PostgreSQL의 pgvector"],
    },
]);
