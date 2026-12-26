use chrono::{DateTime, Utc};
use serde::Serialize;

use super::messages::{Message, Speaker};
use crate::agreements::{AgreementState, Heard, Origin, StageAgreements};

/// 화면에 알리는 말 하나. AI 의 말은 제안을 나눠 놓은 모양이다.
#[derive(Serialize)]
pub struct ShownMessage {
    id: i64,
    speaker: Speaker,
    /// 제안을 뺀 말.
    body: String,
    proposals: Vec<Proposal>,
    created_at: DateTime<Utc>,
}

/// AI 의 말에 든 제안 하나.
#[derive(Serialize)]
struct Proposal {
    /// 그 말 안에서 몇 번째인가. 1부터다.
    no: i16,
    text: String,
    state: ProposalState,
}

/// 제안의 상태. 저장하지 않고, 그 제안에서 나온 합의로 정한다.
#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum ProposalState {
    /// 합의한 적이 없다.
    Proposed,
    Agreed,
    Discarded,
}

impl From<Option<AgreementState>> for ProposalState {
    fn from(agreement: Option<AgreementState>) -> Self {
        match agreement {
            None => Self::Proposed,
            Some(AgreementState::Agreed) => Self::Agreed,
            Some(AgreementState::Discarded) => Self::Discarded,
        }
    }
}

impl ShownMessage {
    /// 제안을 나누고, 이 단계의 합의를 보고 제안마다 상태를 붙인다.
    pub fn new(message: Message, agreements: &StageAgreements) -> Self {
        let message_id = message.id;
        let heard = hear(message.speaker, message.body);
        let proposals = (1..).zip(heard.proposals).map(|(no, sentence)| Proposal {
            no,
            text: sentence.as_str().to_owned(),
            state: ProposalState::from(agreements.state_of(Origin {
                message_id,
                proposal_no: no,
            })),
        });
        Self {
            id: message_id,
            speaker: message.speaker,
            body: heard.body,
            proposals: proposals.collect(),
            created_at: message.created_at,
        }
    }
}

/// AI 의 말에서만 제안을 나눈다. 사람의 말은 표기가 있어도 적은 그대로다.
fn hear(speaker: Speaker, body: String) -> Heard {
    match speaker {
        Speaker::Ai => Heard::from_answer(&body),
        Speaker::Person => Heard {
            body,
            proposals: Vec::new(),
        },
    }
}
