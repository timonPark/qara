import type { ReactNode } from "react";
import { todoBefore } from "../confirm/confirm-stage";
import type { SlotProps } from "../stage-slots";
import { MakeButton, type MakeWords } from "./make-button";
import { STALE_SCREEN } from "./make-trouble-alert";
import { usePrd } from "./prd-frame";

const WORDS: MakeWords = {
  button: "PRD 쓰기",
  intro: "프로토타입까지 정한 내용으로 PRD 전체를 씁니다.",
  doing: "PRD 를 쓰는 중입니다.",
  guides: {
    bad_format: {
      title: "AI 의 답을 PRD 로 쓸 수 없어요",
      todo: "빠진 절이 있거나 모양이 달라 저장하지 않았습니다. PRD 쓰기를 다시 눌러 주세요.",
    },
    truncated: {
      title: "PRD 가 끝까지 오지 않았어요",
      todo: "AI 의 답이 도중에 잘려 저장하지 않았습니다. PRD 쓰기를 다시 눌러 주세요.",
    },
    input_too_long: {
      title: "AI 에 보낼 내용이 너무 길어요",
      todo: "프로토타입까지 정한 내용이 AI 가 한 번에 받는 길이를 넘었습니다. AI 설정에서 다른 AI 를 고른 뒤 다시 해 주세요.",
      inSettings: true,
    },
  },
  notReady: { title: "앞 단계가 확정돼 있지 않아 쓰지 못했어요", todo: STALE_SCREEN },
  notMade: "PRD 를 쓰지 못했어요",
  retry: "PRD 쓰기를 다시 눌러 주세요.",
};

/** PRD 의 첫 버전을 쓰는 버튼. 앞 단계를 모두 확정해야 켜진다. */
export function WritePrd({ instance, stage }: SlotProps): ReactNode {
  const why = todoBefore(instance.stages, stage);
  return <MakeButton work={usePrd()} words={WORDS} why={why} />;
}
