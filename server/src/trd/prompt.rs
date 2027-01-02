use super::answers::Answers;
use super::candidates::{CANDIDATES, Candidate, Seat};
use super::checking::Problem;
use crate::prompt_text::section;

/// 무엇을 하는가.
const TASK: &str = "\
당신은 소프트웨어 설계자입니다. 아래의 PRD 와 답을 읽고, 이 앱을 만들 기술의 구성이 서로 다른 안 3종을 추천합니다.
- 기술은 후보 목록에서 고릅니다. 후보에 적힌 \"고르는 때\"와 PRD 의 요구사항을 견주어 고릅니다.
- 세 안은 기술이 하나 이상 서로 달라야 합니다. 이름만 다른 안을 만들지 않습니다.
- 답하지 않은 질문은 PRD 를 읽고 어울리는 쪽으로 정합니다.
- 로컬 개발까지만 생각합니다. 배포, 서버 구성, 모니터링 도구는 넣지 않습니다.";

/// 구성의 자리마다 지킬 것.
const SEATS: &str = "\
- screen: 웹 화면의 기술 하나입니다. 웹을 만들지 않으면 null 입니다.
- mobile: 모바일 앱의 기술입니다. 모바일 앱을 만들지 않으면 빈 목록입니다. 무엇을 만드는지의 답이 \"웹과 모바일 앱\"이면 screen 과 mobile 이 모두 있어야 합니다.
- server: 서버의 기술입니다. 서버를 따로 두지 않으면 빈 목록입니다. Python / PySpark 는 다른 서버 기술에 더해서만 씁니다.
- base_storage: 기본 저장소 하나입니다. 꼭 있어야 합니다.
- extra_storages: 기본 저장소로 해결되지 않을 때만 더하는 저장소입니다. 저마다 더한 까닭을 reason 에 한 문장으로 적습니다. 없으면 빈 목록입니다.
- others: 위 자리에 들지 않는, 사용자가 적은 기술만 넣습니다. 없으면 빈 목록입니다.";

/// 사용자가 적은 기술을 다루는 방법.
const FROM_USER: &str = "\
- \"꼭 써야 하거나 익숙한 기술\"의 답에서 기술 이름을 읽어, 후보에 없는 것이라도 세 안 모두에 넣고 from_user 를 true 로 적습니다. 나머지 기술은 false 입니다.
- 후보에 있는 기술이면 candidate 와 name 에 후보의 이름을 그대로 적습니다. 후보에 없으면 candidate 는 null 이고 name 은 사용자가 적은 글자 그대로입니다.
- screen 과 base_storage 에는 하나만 들어갑니다. 사용자가 거기에 들어갈 기술을 둘 이상 적었으면 먼저 적은 것을 그 자리에, 나머지를 others 에 넣습니다.
- 사용자가 적지 않은 기술은 후보에서만 고릅니다.
- 답에 기술 이름이 없으면 from_user 가 true 인 기술도 없습니다.";

/// 답의 모양.
const SHAPE: &str = r#"JSON 하나로만 답합니다. 앞뒤에 설명이나 코드 울타리를 붙이지 않습니다. 파일을 읽거나 쓰지 않습니다.
안은 정확히 셋입니다. 안의 name 은 어떤 안인지 알 수 있는 20자 안의 한국어 이름입니다. 기술 하나는 언제나 candidate, name, from_user 로 적습니다.

{"options": [{"name": "빠른 출시형", "composition": {
  "screen": {"candidate": "Next.js", "name": "Next.js", "from_user": false},
  "mobile": [],
  "server": [],
  "base_storage": {"candidate": "PostgreSQL", "name": "PostgreSQL", "from_user": false},
  "extra_storages": [{"candidate": "Redis", "name": "Redis", "from_user": false, "reason": "더한 까닭"}],
  "others": []
}}]}"#;

/// 구성이 다른 안 3종을 달라는 글.
pub fn options_prompt(prd: &str, answers: &Answers) -> String {
    let sections = [
        section("할 일", TASK),
        section("구성의 자리", SEATS),
        section("사용자가 적은 기술", FROM_USER),
        section("답의 모양", SHAPE),
        section("후보 목록", &candidate_list()),
        section("사용자의 답", &answers.as_text()),
        section("PRD", &format!("<prd>\n{prd}\n</prd>")),
    ];
    sections.join("\n\n")
}

/// 쓸 수 없는 답이 와서 같은 것을 다시 달라는 글. 무엇이 걸렸는지 함께 적는다.
pub fn again_prompt(first: &str, problem: Problem) -> String {
    let why = format!(
        "앞서 보낸 답은 쓸 수 없었습니다. {}\n이것을 고쳐, 안 셋을 모두 담은 답 전체를 다시 보냅니다.",
        problem.as_text()
    );
    [first, &section("다시 부탁하는 까닭", &why)].join("\n\n")
}

/// 후보를 자리마다 나눠 한 줄에 하나씩 적은 글.
fn candidate_list() -> String {
    let seats = [
        ("screen", Seat::Screen),
        ("mobile", Seat::Mobile),
        ("server", Seat::Server),
        ("base_storage", Seat::BaseStorage),
        ("extra_storages", Seat::ExtraStorage),
    ];
    let groups = seats.map(|(title, seat)| {
        let seated = CANDIDATES.iter().filter(|one| one.seat == seat);
        let lines: Vec<String> = seated.map(line_of).collect();
        format!("{title}\n{}", lines.join("\n"))
    });
    groups.join("\n\n")
}

/// 후보 하나의 이름과 특성.
fn line_of(one: &Candidate) -> String {
    let native = if one.native { " (네이티브)" } else { "" };
    format!("- `{}`{native}: {}", one.name, one.fits)
}
