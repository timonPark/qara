use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Type};

use crate::api_error::ApiError;

/// 무엇을 만드는가.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
pub enum Target {
    Web,
    Mobile,
    Both,
}

/// 누가 만드는가.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
pub enum Builder {
    Solo,
    Team,
}

/// 얼마나 많이 쓰는가.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
pub enum Scale {
    Small,
    Medium,
    Large,
}

/// 무엇이 가장 중요한가. 점수표의 기준과 이름이 같다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
pub enum Priority {
    Speed,
    Familiarity,
    Maintenance,
    Scalability,
    SecurityCost,
}

/// 분석하기 전에 묻는 다섯 가지의 답. 답하지 않은 것은 비어 있다.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, FromRow)]
#[serde(default)]
pub struct Answers {
    pub target: Option<Target>,
    pub builder: Option<Builder>,
    pub scale: Option<Scale>,
    pub priority: Option<Priority>,
    /// 꼭 써야 하거나 익숙한 기술. 적은 그대로다.
    pub required_tech: Option<String>,
}

impl Target {
    /// 화면에 보인 보기.
    fn label(self) -> &'static str {
        match self {
            Self::Web => "웹",
            Self::Mobile => "모바일 앱",
            Self::Both => "웹과 모바일 앱",
        }
    }
}

impl Builder {
    /// 화면에 보인 보기.
    fn label(self) -> &'static str {
        match self {
            Self::Solo => "혼자, AI 코딩 도구와 함께",
            Self::Team => "여러 명이 함께",
        }
    }
}

impl Scale {
    /// 화면에 보인 보기.
    fn label(self) -> &'static str {
        match self {
            Self::Small => "수십 명까지",
            Self::Medium => "수백~수천 명",
            Self::Large => "그보다 많음",
        }
    }
}

impl Priority {
    /// 화면에 보인 보기.
    fn label(self) -> &'static str {
        match self {
            Self::Speed => "빨리 만들기",
            Self::Familiarity => "아는 기술로 만들기",
            Self::Maintenance => "관리하기 쉬움",
            Self::Scalability => "사용자가 늘어도 버팀",
            Self::SecurityCost => "보안과 비용",
        }
    }
}

/// 꼭 써야 하거나 익숙한 기술에 적을 수 있는 글자 수.
const MOST_TECH_CHARACTERS: usize = 200;

impl Answers {
    /// 저장할 수 있는 답인지 본다. 빈칸만 적은 기술은 답하지 않은 것으로 바꾼다.
    pub fn checked(self) -> Result<Self, ApiError> {
        let required_tech = self.required_tech.filter(|tech| !tech.trim().is_empty());
        let length = required_tech
            .as_ref()
            .map_or(0, |tech| tech.chars().count());
        if length > MOST_TECH_CHARACTERS {
            return Err(ApiError::RequiredTechTooLong);
        }
        Ok(Self {
            required_tech,
            ..self
        })
    }

    /// 사용자가 적은 기술의 글에서 이 말이 처음 나오는 자리. 대소문자는 가리지 않는다.
    pub fn position_of(&self, word: &str) -> Option<usize> {
        let written = self.required_tech.as_ref()?;
        written.to_lowercase().find(&word.to_lowercase())
    }

    /// 질문과 답을 한 줄에 하나씩 적은 글. 답하지 않은 것도 그렇다고 적는다.
    pub fn as_text(&self) -> String {
        let answered = [
            ("무엇을 만드나요", self.target.map(Target::label)),
            ("누가 만드나요", self.builder.map(Builder::label)),
            ("얼마나 많이 쓰나요", self.scale.map(Scale::label)),
            ("무엇이 가장 중요한가요", self.priority.map(Priority::label)),
            ("꼭 써야 하거나 익숙한 기술", self.required_tech.as_deref()),
        ];
        let lines = answered
            .map(|(question, answer)| format!("- {question}: {}", answer.unwrap_or("답하지 않음")));
        lines.join("\n")
    }
}
