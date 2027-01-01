//! PRD 의 모양. AI 에게 시킬 때와, 받은 답이 온전한지 볼 때 함께 쓴다.

/// PRD 의 절. 이 순서로 둔다.
pub const SECTIONS: [&str; 8] = [
    "배경과 문제",
    "대상과 목표",
    "MVP 범위",
    "사용자 흐름",
    "기능 요구사항",
    "이번에 하지 않는 것",
    "완료 조건",
    "확인이 필요한 것",
];

/// 답에서 PRD 만 꺼낸다. 제목, 결론 문단, 여덟 절 가운데 하나라도 없으면 `None` 이다.
pub fn whole_prd(answer: &str) -> Option<&str> {
    let prd = unfence(answer);
    let (title, content) = prd.split_once('\n')?;
    let is_shaped =
        is_title(title) && starts_with_conclusion(content) && has_every_section(content);
    (is_shaped && has_paired_fences(prd)).then_some(prd)
}

/// 답 전체를 감싼 코드 울타리와 앞뒤의 빈 줄을 뗀다. 안에 든 코드 묶음은 그대로 둔다.
fn unfence(answer: &str) -> &str {
    let answer = answer.trim();
    let opened = answer.split_once('\n');
    let inside = opened
        .filter(|(first, _)| is_fence(first))
        .map_or(answer, |(_, rest)| rest);
    let (before, last) = inside.rsplit_once('\n').unwrap_or(("", inside));
    // 짝이 맞으면 마지막 울타리는 안에 든 코드 묶음의 끝이다.
    let prd = if is_fence(last) && !has_paired_fences(inside) {
        before
    } else {
        inside
    };
    prd.trim()
}

/// 코드 묶음이 모두 닫혀 있는가. 아니면 답을 감싼 울타리 뒤에 다른 말이 붙었거나 답이 잘린 것이다.
fn has_paired_fences(text: &str) -> bool {
    text.lines().filter(|line| is_fence(line)).count() % 2 == 0
}

/// 코드 묶음을 열거나 닫는 줄인가.
fn is_fence(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with("```") || line.starts_with("~~~")
}

/// 글이 있는 첫 단계 제목인가.
fn is_title(line: &str) -> bool {
    line.strip_prefix("# ")
        .is_some_and(|text| !text.trim().is_empty())
}

/// 처음 나오는 것이 문단인가. 화면이 이 문단을 큰 결론으로 보여 준다.
fn starts_with_conclusion(content: &str) -> bool {
    let is_blank = |line: &&str| line.trim().is_empty();
    let mut lines = content.lines().skip_while(is_blank);
    let begins = lines.next().is_some_and(is_paragraph);
    // 문단 바로 아래에 밑줄이 있으면 마크다운은 그 문단을 제목으로 읽는다.
    begins && !lines.take_while(|line| !is_blank(line)).any(is_underline)
}

/// 문단이 아닌 것이 시작되는 글자.
const BLOCK_STARTS: [&str; 10] = ["#", "- ", "* ", "+ ", ">", "|", "<", "![", "```", "~~~"];

/// 문단이 시작되는 줄인가.
fn is_paragraph(line: &str) -> bool {
    if line.starts_with("    ") || line.starts_with('\t') {
        return false; // 들여 쓴 코드 묶음이다.
    }
    let line = line.trim_start();
    let after_number = line.trim_start_matches(|letter: char| letter.is_ascii_digit());
    let is_numbered = after_number.len() < line.len()
        && (after_number.starts_with(". ") || after_number.starts_with(") "));
    let is_block = BLOCK_STARTS.iter().any(|start| line.starts_with(start));
    !(is_numbered || is_block || is_rule(line))
}

/// 가로줄인가.
fn is_rule(line: &str) -> bool {
    is_all_of(line, &['-', '*', '_'])
}

/// 바로 위의 문단을 제목으로 바꾸는 밑줄인가.
fn is_underline(line: &str) -> bool {
    is_all_of(line, &['-', '='])
}

/// 이 글자들 가운데 하나로만 된 줄인가.
fn is_all_of(line: &str, marks: &[char]) -> bool {
    let line = line.trim();
    let is_all = |mark: &char| line.chars().all(|letter| letter == *mark);
    !line.is_empty() && marks.iter().any(is_all)
}

/// 여덟 절의 제목이 모두 있는가. 코드 묶음 안의 것은 제목이 아니다.
fn has_every_section(content: &str) -> bool {
    let in_code = content.lines().scan(false, |is_open, line| {
        *is_open ^= is_fence(line);
        Some((*is_open, line))
    });
    let headings: Vec<&str> = in_code
        .filter(|(is_open, _)| !is_open)
        .filter_map(|(_, line)| line.strip_prefix("## "))
        .map(str::trim)
        .collect();
    SECTIONS.iter().all(|name| headings.contains(name))
}
