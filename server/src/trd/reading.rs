use serde::Deserialize;

use super::answers::Answers;
use super::checking::{Problem, check_options};
use super::composition::TrdOption;

/// AI 의 답에 담긴 안들.
#[derive(Deserialize)]
struct SentOptions {
    options: Vec<TrdOption>,
}

/// AI 의 답에서 저장해도 되는 안 3종을 읽는다. 쓸 수 없으면 까닭을 돌려준다.
pub fn read_options(answer: &str, answers: &Answers) -> Result<Vec<TrdOption>, Problem> {
    let options = options_in(answer).ok_or(Problem::Unreadable)?;
    check_options(&options, answers)?;
    Ok(options)
}

/// AI 의 답에서 안들을 읽는다. 앞뒤에 다른 말이나 코드 울타리가 붙어 있어도 읽는다. 정해진 모양이 아니면 `None` 이다.
fn options_in(answer: &str) -> Option<Vec<TrdOption>> {
    let whole = answer.get(answer.find('{')?..=answer.rfind('}')?)?;
    let sent: SentOptions = serde_json::from_str(whole).ok()?;
    let settle = |option: TrdOption| TrdOption {
        composition: option.composition.settled(),
        ..option
    };
    Some(sent.options.into_iter().map(settle).collect())
}
