import type { ReactNode } from "react";
import { todoBefore } from "../confirm/confirm-stage";
import type { SlotProps } from "../stage-slots";
import { MakeButton, type MakeWords } from "./make-button";
import { STALE_SCREEN } from "../making/make-trouble-alert";
import { usePrd } from "./prd-frame";
import { prdTroubleWords } from "./prd-trouble-words";

const WORDS: MakeWords = {
  button: "PRD 쓰기",
  intro: "프로토타입까지 정한 내용으로 PRD 전체를 씁니다.",
  doing: "PRD 를 쓰는 중입니다.",
  ...prdTroubleWords("PRD 쓰기를 다시 눌러 주세요.", STALE_SCREEN),
};

/** PRD 의 첫 버전을 쓰는 버튼. 앞 단계를 모두 확정해야 켜진다. */
export function WritePrd({ instance, stage }: SlotProps): ReactNode {
  const why = todoBefore(instance.stages, stage);
  return <MakeButton work={usePrd()} words={WORDS} why={why} />;
}
