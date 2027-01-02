use serde::{Deserialize, Serialize};

use super::candidates::{Candidate, Seat, candidate_named};

/// 구성에 든 기술 하나.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Technology {
    /// 후보의 이름. 후보가 아니면 없다.
    #[serde(default)]
    pub candidate: Option<String>,
    /// 후보이면 후보의 이름이고, 아니면 사용자가 적은 글자다.
    pub name: String,
    /// 사용자가 꼭 써야 하거나 익숙하다고 적은 것인가.
    #[serde(default)]
    pub from_user: bool,
}

/// 기본 저장소로 해결되지 않아 더한 저장소와 그 이유.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct ExtraStorage {
    #[serde(flatten)]
    pub technology: Technology,
    /// AI 가 적지 않았으면 비어 있다.
    #[serde(default)]
    pub reason: String,
}

/// 안 하나가 고른 기술의 묶음.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Composition {
    #[serde(default)]
    pub screen: Option<Technology>,
    #[serde(default)]
    pub mobile: Vec<Technology>,
    /// 서버를 따로 두지 않으면 비어 있다.
    #[serde(default)]
    pub server: Vec<Technology>,
    pub base_storage: Technology,
    #[serde(default)]
    pub extra_storages: Vec<ExtraStorage>,
    /// 위 자리에 들지 않는, 사용자가 적은 기술.
    #[serde(default)]
    pub others: Vec<Technology>,
}

/// 추천하는 안 하나.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct TrdOption {
    pub name: String,
    pub composition: Composition,
}

impl Technology {
    /// AI 가 후보에 다른 이름을 붙였어도 후보의 이름으로 바꾼다. 후보가 아니면 후보라는 표시를 지운다.
    fn settled(self) -> Self {
        let Self {
            candidate,
            name,
            from_user,
        } = self;
        let found = candidate.as_deref().and_then(candidate_named);
        let found = found.or_else(|| candidate_named(&name));
        Self {
            candidate: found.map(|one| one.name.to_owned()),
            name: found.map_or(name, |one| one.name.to_owned()),
            from_user,
        }
    }

    /// 이 기술의 후보. 후보가 아니면 없다.
    fn known(&self) -> Option<&'static Candidate> {
        self.candidate.as_deref().and_then(candidate_named)
    }

    /// 이 자리에 들어가는 후보인가.
    pub fn fits(&self, seat: Seat) -> bool {
        self.known().is_some_and(|one| one.seat == seat)
    }

    /// 글에 이 기술이 적혀 있는지 찾는 말. 후보가 아니면 적은 글자 그대로다.
    pub fn search_word(&self) -> &str {
        self.known().map_or(&self.name, |one| one.search_word)
    }
}

impl Composition {
    /// 모든 자리의 기술.
    pub fn technologies(&self) -> Vec<&Technology> {
        let extra = self.extra_storages.iter().map(|one| &one.technology);
        let single = self.screen.iter().chain([&self.base_storage]);
        let listed = self.mobile.iter().chain(&self.server).chain(&self.others);
        single.chain(listed).chain(extra).collect()
    }

    /// 모든 기술의 이름을 후보의 이름으로 맞춘다.
    pub fn settled(self) -> Self {
        let settle = |all: Vec<Technology>| all.into_iter().map(Technology::settled).collect();
        let extra_storages = self.extra_storages.into_iter();
        Self {
            screen: self.screen.map(Technology::settled),
            mobile: settle(self.mobile),
            server: settle(self.server),
            base_storage: self.base_storage.settled(),
            extra_storages: extra_storages.map(ExtraStorage::settled).collect(),
            others: settle(self.others),
        }
    }
}

impl ExtraStorage {
    /// 기술의 이름을 후보의 이름으로 맞춘다.
    fn settled(self) -> Self {
        Self {
            technology: self.technology.settled(),
            ..self
        }
    }
}
