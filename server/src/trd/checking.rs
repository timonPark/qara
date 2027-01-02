use std::collections::BTreeSet;

use super::answers::{Answers, Target};
use super::candidates::Seat;
use super::composition::{Composition, Technology, TrdOption};

/// AI 가 보낸 안을 쓸 수 없는 까닭.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// 정해진 모양의 JSON 이 아니다. 기본 저장소가 없거나 둘인 것도 여기에 든다.
    Unreadable,
    NotThree,
    UnfitName,
    NoScreen,
    NoMobile,
    OnlyPySpark,
    /// 후보인데 기본 저장소가 아닌 것이 기본 저장소 자리에 있다.
    NotBaseStorage,
    /// 기본 저장소의 후보를 추가 저장소에 넣었다.
    SecondBaseStorage,
    NoReason,
    /// 후보도 아니고 사용자가 적지도 않은 기술이 있다.
    UnknownTechnology,
    /// 사용자가 적지 않은 기술을 `others` 에 넣었다.
    StrangeOther,
    /// 하나만 들어가는 자리에, 사용자가 먼저 적은 기술이 없다.
    SeatTaken,
    /// 사용자가 적은 기술이 세 안에 똑같이 있지 않다.
    UnevenFromUser,
    SameCompositions,
}

// 길어서 따로 둔 글.
const UNREADABLE: &str =
    "답이 정해진 모양의 JSON 이 아닙니다. base_storage 는 비우지 않고 기술 하나만 적습니다.";
const SECOND_BASE_STORAGE: &str = "extra_storages 에 기본 저장소의 후보가 있습니다. 기본 저장소는 하나입니다. 사용자가 적은 것이면 others 에 넣습니다.";
const SEAT_TAKEN: &str =
    "screen 이나 base_storage 에, 사용자가 가장 먼저 적은 기술이 들어 있지 않습니다.";

impl Problem {
    /// AI 에 고쳐 달라고 할 때 적는 글.
    pub fn as_text(self) -> &'static str {
        match self {
            Self::Unreadable => UNREADABLE,
            Self::NotThree => "안이 정확히 셋이 아닙니다.",
            Self::UnfitName => "안의 name 이 비었거나 너무 깁니다.",
            Self::NoScreen => "웹을 만드는데 screen 이 없는 안이 있습니다.",
            Self::NoMobile => "모바일 앱을 만드는데 mobile 이 빈 안이 있습니다.",
            Self::OnlyPySpark => "server 가 Python / PySpark 뿐인 안이 있습니다.",
            Self::NotBaseStorage => "base_storage 에 기본 저장소의 후보가 아닌 후보가 있습니다.",
            Self::SecondBaseStorage => SECOND_BASE_STORAGE,
            Self::NoReason => "extra_storages 에 reason 이 없는 것이 있습니다.",
            Self::UnknownTechnology => "후보도 아니고 사용자가 적지도 않은 기술이 있습니다.",
            Self::StrangeOther => "others 에 사용자가 적지 않은 기술이 있습니다.",
            Self::SeatTaken => SEAT_TAKEN,
            Self::UnevenFromUser => "사용자가 적은 기술이 세 안에 똑같이 들어 있지 않습니다.",
            Self::SameCompositions => "구성이 같은 안이 있습니다.",
        }
    }
}

/// 안의 이름에 쓸 수 있는 글자 수. 저장하는 칸의 크기다.
const MOST_NAME_CHARACTERS: usize = 40;

/// 받은 안들을 저장해도 되는지 본다. 안 되면 처음 걸린 까닭을 돌려준다.
pub fn check_options(options: &[TrdOption], answers: &Answers) -> Result<(), Problem> {
    if options.len() != 3 {
        return Err(Problem::NotThree);
    }
    for option in options {
        check_option(option, answers)?;
    }
    let from_user = options.iter().map(|one| names(one, |tech| tech.from_user));
    let whole = options.iter().map(|one| names(one, |_| true));
    if from_user.collect::<BTreeSet<_>>().len() != 1 {
        return Err(Problem::UnevenFromUser);
    }
    if whole.collect::<BTreeSet<_>>().len() != options.len() {
        return Err(Problem::SameCompositions);
    }
    Ok(())
}

/// 이 안의 구성에 든 기술 가운데 `wanted` 인 것의 이름들. 대소문자만 다른 것은 같은 기술이다.
fn names(option: &TrdOption, wanted: impl Fn(&Technology) -> bool) -> BTreeSet<String> {
    let all = option.composition.technologies();
    let wanted = all.into_iter().filter(|tech| wanted(tech));
    wanted.map(|tech| tech.name.to_lowercase()).collect()
}

/// 안 하나만 보고 알 수 있는 것을 점검한다.
fn check_option(option: &TrdOption, answers: &Answers) -> Result<(), Problem> {
    let length = option.name.chars().count();
    if option.name.trim().is_empty() || length > MOST_NAME_CHARACTERS {
        return Err(Problem::UnfitName);
    }
    let composition = &option.composition;
    check_target(composition, answers.target)?;
    check_server(composition)?;
    check_storages(composition)?;
    check_sources(composition, answers)?;
    check_single_seats(composition, answers)
}

/// 만들려는 것의 자리가 있는가.
fn check_target(composition: &Composition, target: Option<Target>) -> Result<(), Problem> {
    let (web, mobile) = match target {
        None => (false, false),
        Some(Target::Web) => (true, false),
        Some(Target::Mobile) => (false, true),
        Some(Target::Both) => (true, true),
    };
    if web && composition.screen.is_none() {
        return Err(Problem::NoScreen);
    }
    if mobile && composition.mobile.is_empty() {
        return Err(Problem::NoMobile);
    }
    Ok(())
}

/// 다른 서버 기술에 더해서만 쓰는 후보.
const PYSPARK: &str = "Python / PySpark";

/// 서버가 PySpark 뿐이 아닌가.
fn check_server(composition: &Composition) -> Result<(), Problem> {
    let server = &composition.server;
    if !server.is_empty() && server.iter().all(|tech| tech.name == PYSPARK) {
        return Err(Problem::OnlyPySpark);
    }
    Ok(())
}

/// 기본 저장소가 하나이고, 추가 저장소마다 더한 이유가 있는가. 후보가 아닌 것은 무엇인지 알 수 없어 AI 를 믿는다.
fn check_storages(composition: &Composition) -> Result<(), Problem> {
    let base = &composition.base_storage;
    if base.candidate.is_some() && !base.fits(Seat::BaseStorage) {
        return Err(Problem::NotBaseStorage);
    }
    let extra = &composition.extra_storages;
    if extra
        .iter()
        .any(|one| one.technology.fits(Seat::BaseStorage))
    {
        return Err(Problem::SecondBaseStorage);
    }
    if extra.iter().any(|one| one.reason.trim().is_empty()) {
        return Err(Problem::NoReason);
    }
    Ok(())
}

/// 모든 기술이 후보이거나 사용자가 적은 것인가.
fn check_sources(composition: &Composition, answers: &Answers) -> Result<(), Problem> {
    let is_sourced = |tech: &&Technology| {
        let is_known = tech.candidate.is_some();
        let is_written = !tech.name.trim().is_empty() && answers.position_of(&tech.name).is_some();
        // 후보는 사용자가 다른 글자로 적었을 수 있어, 적은 것이 아예 없을 때만 걸러 낸다.
        let could_be_written = is_written || (is_known && answers.required_tech.is_some());
        if tech.from_user {
            could_be_written
        } else {
            is_known
        }
    };
    if !composition.technologies().iter().all(is_sourced) {
        return Err(Problem::UnknownTechnology);
    }
    if !composition.others.iter().all(|tech| tech.from_user) {
        return Err(Problem::StrangeOther);
    }
    Ok(())
}

/// 하나만 들어가는 자리에 사용자가 적은 기술이 겹치면, 먼저 적은 것이 그 자리에 있는가.
fn check_single_seats(composition: &Composition, answers: &Answers) -> Result<(), Problem> {
    let seats = [
        (Seat::Screen, composition.screen.as_ref()),
        (Seat::BaseStorage, Some(&composition.base_storage)),
    ];
    let is_right = |(seat, seated): (Seat, Option<&Technology>)| {
        let mut left_out = composition.others.iter().filter(|tech| tech.fits(seat));
        left_out.all(|other| seated.is_some_and(|seated| comes_first(seated, other, answers)))
    };
    let all_right = seats.into_iter().all(is_right);
    all_right.then_some(()).ok_or(Problem::SeatTaken)
}

/// `seated` 가 사용자가 적은 것이고 `other` 보다 먼저 적혔는가. 다른 글자로 적어 찾을 수 없으면 AI 를 믿는다.
fn comes_first(seated: &Technology, other: &Technology, answers: &Answers) -> bool {
    let position = |tech: &Technology| answers.position_of(tech.search_word());
    let in_order = match (position(seated), position(other)) {
        (Some(seated), Some(other)) => seated <= other,
        _ => true,
    };
    seated.from_user && in_order
}
