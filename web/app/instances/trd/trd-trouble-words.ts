import { STALE_SCREEN, type TroubleWords } from "../making/make-trouble-alert";

/** 다시 분석하는 방법. */
const RETRY = "PRD 분석 시작을 다시 눌러 주세요.";

/** PRD 를 분석하지 못했을 때의 글. */
export const ANALYSIS_TROUBLES: TroubleWords = {
  guides: {
    bad_format: {
      title: "AI 의 답으로 안을 만들 수 없어요",
      todo: `두 번 부탁했지만 빠지거나 맞지 않는 것이 있어 저장하지 않았습니다. ${RETRY}`,
    },
    truncated: {
      title: "AI 의 답이 끝까지 오지 않았어요",
      todo: `AI 의 답이 도중에 잘려 저장하지 않았습니다. ${RETRY}`,
    },
    input_too_long: {
      title: "AI 에 보낼 내용이 너무 길어요",
      todo: "PRD 가 AI 가 한 번에 받는 길이를 넘었습니다. AI 설정에서 다른 AI 를 고른 뒤 다시 해 주세요.",
      inSettings: true,
    },
  },
  notReady: { title: "PRD 가 확정돼 있지 않아 분석하지 못했어요", todo: STALE_SCREEN },
  notMade: "PRD 를 분석하지 못했어요",
  retry: RETRY,
};
