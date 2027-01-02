//! `docs/qara-tech-scores.md` 의 점수표와 계열의 표가 PRD 5장, 그리고 코드의 표와 맞는지 본다.

mod document;

use document::{ScoredCandidate, candidates_in_the_prd, documented_families, scored_candidates};
use qara_server::trd::{
    BASE_SCORES, CandidateScores, FAMILIES, Family, FamilyTable, ScoreTable, TableCriterion,
};

#[test]
fn the_document_scores_every_candidate_of_the_prd_and_nothing_else() {
    let documented: Vec<String> = scored_candidates()
        .into_iter()
        .map(|scored| scored.candidate)
        .collect();

    assert_eq!(documented.len(), 43);
    assert_eq!(documented, candidates_in_the_prd());
}

#[test]
fn every_score_is_from_one_to_five_with_a_reason_and_three_without_grounds() {
    for scored in scored_candidates() {
        for grade in scored.grades {
            let without_grounds = grade.reason.starts_with("근거 없음");
            let fits = (1..=5).contains(&grade.score) && !grade.reason.is_empty();

            assert!(fits, "{}: {grade:?}", scored.candidate);
            assert!(
                !without_grounds || grade.score == 3,
                "{}: {grade:?}",
                scored.candidate
            );
        }
    }
}

/// 기준마다 점수가 다른 후보 하나만 있는 점수표.
const ONE_CANDIDATE: ScoreTable = ScoreTable::new(&[CandidateScores {
    candidate: "Go / Gin",
    speed: 1,
    maintenance: 2,
    scalability: 4,
    security_cost: 5,
}]);

#[test]
fn finds_a_score_by_the_candidate_and_the_criterion() {
    let scores = TableCriterion::ALL.map(|one| ONE_CANDIDATE.score_of("Go / Gin", one));

    assert_eq!(scores, [Some(1), Some(2), Some(4), Some(5)]);
}

#[test]
fn has_no_score_for_a_name_that_is_not_a_candidate() {
    let score = ONE_CANDIDATE.score_of("Gin", TableCriterion::Speed);

    assert_eq!(score, None);
}

#[test]
fn names_the_criteria_by_their_keys() {
    let keys = serde_json::to_value(TableCriterion::ALL).unwrap();

    let expected = ["speed", "maintenance", "scalability", "security_cost"];
    assert_eq!(keys, serde_json::json!(expected));
}

#[test]
fn the_base_scores_are_the_same_as_the_document() {
    let documented = scored_candidates();
    let in_the_document: Vec<_> = documented.iter().map(documented_scores).collect();

    let in_the_code: Vec<_> = BASE_SCORES.candidates().map(coded_scores).collect();

    assert_eq!(in_the_code, in_the_document);
}

/// 문서의 한 줄에 있는 이름과 네 점수.
fn documented_scores(scored: &ScoredCandidate) -> (&str, [Option<u8>; 4]) {
    let scores = scored.grades.each_ref().map(|grade| Some(grade.score));
    (&scored.candidate, scores)
}

/// 코드의 기본 점수표에서 이 이름으로 찾은 네 점수.
fn coded_scores(candidate: &'static str) -> (&'static str, [Option<u8>; 4]) {
    let scores = TableCriterion::ALL.map(|one| BASE_SCORES.score_of(candidate, one));
    (candidate, scores)
}

/// 계열 하나만 있는 계열의 표.
const ONE_FAMILY: FamilyTable = FamilyTable::new(&[Family {
    name: "Kotlin",
    candidates: &["Kotlin / Spring Boot", "Jetpack Compose"],
}]);

#[test]
fn finds_the_family_of_a_candidate() {
    let families = ["Kotlin / Spring Boot", "Jetpack Compose"].map(|one| ONE_FAMILY.family_of(one));

    assert_eq!(families, [Some("Kotlin"), Some("Kotlin")]);
}

#[test]
fn has_no_family_for_a_candidate_outside_families_or_an_unknown_name() {
    let families = ["SwiftUI", "Kotlin"].map(|one| ONE_FAMILY.family_of(one));

    assert_eq!(families, [None, None]);
}

#[test]
fn the_families_are_the_same_as_the_document() {
    let documented = documented_families();
    let in_the_document = documented
        .iter()
        .map(|one| (&*one.name, strs(&one.candidates)));

    let in_the_code = FAMILIES
        .families()
        .map(|one| (one.name, one.candidates.to_vec()));

    assert_eq!(
        in_the_code.collect::<Vec<_>>(),
        in_the_document.collect::<Vec<_>>()
    );
}

/// 견줄 수 있게 빌려 온 글자들.
fn strs(names: &[String]) -> Vec<&str> {
    names.iter().map(String::as_str).collect()
}

#[test]
fn every_family_has_a_reason() {
    for family in documented_families() {
        assert!(!family.reason.is_empty(), "{}", family.name);
    }
}

#[test]
fn every_family_member_is_a_candidate_and_belongs_to_one_family() {
    let candidates = candidates_in_the_prd();
    let families = documented_families().into_iter();
    let members: Vec<String> = families.flat_map(|one| one.candidates).collect();
    let times = |name: &String| members.iter().filter(|one| *one == name).count();

    let wrong = members
        .iter()
        .filter(|one| !candidates.contains(one) || times(one) > 1);

    assert_eq!(wrong.collect::<Vec<_>>(), Vec::<&String>::new());
}
