//! 문서의 표를 읽는다.
use std::fs;
use std::path::Path;

/// 점수표의 머리 줄. 점수를 읽는 순서다.
const SCORE_HEADER: &str = "| 후보 | 만드는 속도 | 관리 부담 | 확장성 | 보안과 비용 |";

/// 계열의 표의 머리 줄.
const FAMILY_HEADER: &str = "| 계열 | 후보 | 묶은 근거 |";

/// 점수 하나와 그 근거.
#[derive(Debug)]
pub struct Graded {
    pub score: u8,
    pub reason: String,
}

/// 점수표의 한 줄. 점수는 만드는 속도, 관리 부담, 확장성, 보안과 비용의 순서다.
#[derive(Debug)]
pub struct ScoredCandidate {
    pub candidate: String,
    pub grades: [Graded; 4],
}

/// 계열의 표의 한 줄.
#[derive(Debug)]
pub struct DocumentedFamily {
    pub name: String,
    pub candidates: Vec<String>,
    pub reason: String,
}

/// 점수표 문서의 점수표. 적힌 순서대로다.
pub fn scored_candidates() -> Vec<ScoredCandidate> {
    let document = read("qara-tech-scores.md");
    let rows = table_rows(section(&document, "## 점수표", "## "), SCORE_HEADER);
    rows.into_iter().map(scored_candidate).collect()
}

/// 점수표 문서의 계열. 적힌 순서대로다.
pub fn documented_families() -> Vec<DocumentedFamily> {
    let document = read("qara-tech-scores.md");
    let rows = table_rows(section(&document, "## 계열의 표", "## "), FAMILY_HEADER);
    let families = rows.into_iter().map(|cells| DocumentedFamily {
        name: cells[0].clone(),
        candidates: cells[1].split(", ").map(str::to_owned).collect(),
        reason: cells[2].clone(),
    });
    families.collect()
}

/// PRD 5.4 의 서버, 화면과 모바일, 저장소 표에 있는 기술의 이름. 적힌 순서대로다.
pub fn candidates_in_the_prd() -> Vec<String> {
    let prd = read("qara-PRD.md");
    let local = section(&prd, "### 5.4 로컬 실행 환경", "## ");
    let tables = [
        ("**서버**", "| 기술 |"),
        ("**화면과 모바일**", "| 기술 |"),
        ("**저장소**", "| 저장소 |"),
    ];
    let rows = tables.map(|(title, header)| table_rows(section(local, title, "**"), header));
    let names = rows.into_iter().flatten().map(|cells| cells[0].clone());
    names.collect()
}

/// `docs/` 의 문서 하나.
fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../docs")
        .join(name);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// 이 제목의 줄 다음부터, `next` 로 시작하는 줄 앞까지.
fn section<'a>(document: &'a str, title: &str, next: &str) -> &'a str {
    let marked = format!("\n{title}\n");
    let (_, after) = document
        .split_once(&marked)
        .unwrap_or_else(|| panic!("문서에 없는 제목: {title}"));
    let end = after.find(&format!("\n{next}")).unwrap_or(after.len());
    &after[..end]
}

/// 이 글에 있는 표들의 줄. 머리 줄이 `header` 로 시작하지 않는 표가 있으면 실패한다.
fn table_rows(text: &str, header: &str) -> Vec<Vec<String>> {
    let blocks = text.split("\n\n").map(str::trim);
    let tables = blocks.filter(|block| block.starts_with('|'));
    let rows = tables.flat_map(|table| {
        assert!(table.starts_with(header), "머리 줄이 다른 표: {table}");
        table.lines().skip(2)
    });
    rows.map(cells).collect()
}

/// 표 한 줄의 칸들.
fn cells(row: &str) -> Vec<String> {
    let inner = row.trim().trim_matches('|');
    inner
        .split('|')
        .map(|cell| cell.trim().to_owned())
        .collect()
}

/// 점수표의 한 줄을 읽는다. 칸의 모양은 "후보", 그리고 "**점수** 근거" 넷이다.
fn scored_candidate(cells: Vec<String>) -> ScoredCandidate {
    let grades: Vec<Graded> = cells[1..].iter().map(|cell| graded(cell)).collect();
    let grades = grades.try_into().expect("점수는 넷이다");
    ScoredCandidate {
        candidate: cells[0].clone(),
        grades,
    }
}

/// "**4** 근거" 모양의 칸 하나.
fn graded(cell: &str) -> Graded {
    let marked = cell
        .strip_prefix("**")
        .and_then(|rest| rest.split_once("**"));
    let (score, reason) = marked.unwrap_or_else(|| panic!("점수가 없는 칸: {cell}"));
    Graded {
        score: score
            .parse()
            .unwrap_or_else(|_| panic!("정수가 아닌 점수: {cell}")),
        reason: reason.trim().to_owned(),
    }
}
