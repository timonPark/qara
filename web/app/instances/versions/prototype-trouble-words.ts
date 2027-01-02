import type { FailureGuide } from "../../ui/failure-guides";
import type { TroubleWords } from "../making/make-trouble-alert";

/**
 * 프로토타입을 만들지 못했을 때의 글.
 * `retry` 는 다시 만드는 방법이고, `whenNotReady` 는 문제정의에 합의가 없어 거절됐을 때 할 일이다.
 */
export function prototypeTroubleWords(retry: string, whenNotReady: string): TroubleWords {
  // 온전한 문서가 오지 않았다. 형식이 틀린 것과 길이 한도에 걸린 것은 할 일이 같다.
  const cut: FailureGuide = {
    title: "프로토타입이 끝까지 오지 않았어요",
    todo: `AI 의 답이 온전한 화면이 아니라 저장하지 않았습니다. ${retry}`,
  };
  const unchanged: FailureGuide = {
    title: "바뀐 것이 없어 새 버전을 만들지 않았어요",
    todo: `AI 가 지금 버전과 똑같은 화면을 보냈습니다. 고칠 점을 더 자세히 적어 보내거나, ${retry}`,
  };
  return {
    guides: { bad_format: cut, truncated: cut, unchanged },
    notReady: { title: "문제정의에 합의가 없어 만들지 못했어요", todo: whenNotReady },
    notMade: "프로토타입을 만들지 못했어요",
    retry,
  };
}
