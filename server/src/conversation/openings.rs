use crate::ai::Stage;

/// 대화가 비어 있는 단계에 AI 의 말로 보여 줄, 정해 둔 첫 말. 단계를 만드는 이슈가 자기 것을 넣는다.
/// 화면은 대화 읽기로 받아 보여 주므로 여기 말고 다른 곳에 두지 않는다.
pub fn opening_of(kind: Stage) -> Option<&'static str> {
    match kind {
        Stage::Problem => Some(
            "요즘 어떤 일이 불편한지 떠오르는 대로 적어 주세요. 잘 정리되지 않아도 괜찮습니다.",
        ),
        Stage::Definition => Some(
            "이 앱이 누구에게 도움이 되면 좋을지, 무엇이 달라지면 문제가 풀렸다고 할 수 있을지 함께 정리해 봅시다. 먼저 떠오르는 것부터 적어 주세요.",
        ),
        Stage::Prototype => Some(
            "프로토타입에 무엇을 담을지 함께 정리해 봅시다. 꼭 있어야 하는 화면이나 그 화면에서 하고 싶은 일을 떠오르는 대로 적어 주세요.",
        ),
        Stage::Prd | Stage::Trd | Stage::Design => None,
    }
}
