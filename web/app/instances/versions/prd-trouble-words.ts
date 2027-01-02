import type { FailureGuide, OwnGuides } from "../../ui/failure-guides";
import type { TroubleWords } from "../making/make-trouble-alert";

/**
 * PRD 를 쓰지 못했을 때의 글.
 * `retry` 는 다시 쓰는 방법이고, `whenNotReady` 는 앞 단계가 확정돼 있지 않아 거절됐을 때 할 일이다.
 */
export function prdTroubleWords(retry: string, whenNotReady: string): TroubleWords {
  return {
    guides: { ...answerGuides(retry), input_too_long: TOO_LONG },
    notReady: { title: "앞 단계가 확정돼 있지 않아 쓰지 못했어요", todo: whenNotReady },
    notMade: "PRD 를 쓰지 못했어요",
    retry,
  };
}

/** AI 의 답을 새 버전으로 저장하지 않은 까닭마다의 안내. */
function answerGuides(retry: string): OwnGuides {
  return {
    bad_format: {
      title: "AI 의 답을 PRD 로 쓸 수 없어요",
      todo: `빠진 절이 있거나 모양이 달라 저장하지 않았습니다. ${retry}`,
    },
    truncated: {
      title: "PRD 가 끝까지 오지 않았어요",
      todo: `AI 의 답이 도중에 잘려 저장하지 않았습니다. ${retry}`,
    },
    unchanged: {
      title: "바뀐 것이 없어 새 버전을 만들지 않았어요",
      todo: `AI 가 지금 버전과 똑같은 PRD 를 보냈습니다. 고칠 점을 더 자세히 적어 보내거나, ${retry}`,
    },
  };
}

/** 보낼 내용이 AI 가 받는 길이를 넘었다. 이미 정한 내용은 줄일 수 없다. */
const TOO_LONG: FailureGuide = {
  title: "AI 에 보낼 내용이 너무 길어요",
  todo: "지금까지 정한 내용과 피드백이 AI 가 한 번에 받는 길이를 넘었습니다. AI 설정에서 다른 AI 를 고른 뒤 다시 해 주세요.",
  inSettings: true,
};
