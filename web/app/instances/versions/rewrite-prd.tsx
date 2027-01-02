import type { ReactNode } from "react";
import { todoBefore } from "../confirm/confirm-stage";
import type { SlotProps } from "../stage-slots";
import { type MakeWords, RemakeButton } from "./make-button";
import { STALE_SCREEN, unchangedGuide } from "../making/make-trouble-alert";
import { usePrd } from "./prd-frame";
import { prdTroubleWords } from "./prd-trouble-words";

const RETRY = "바뀐 내용으로 다시 쓰기를 다시 눌러 주세요.";

const TROUBLE_WORDS = prdTroubleWords(RETRY, STALE_SCREEN);

const WORDS: MakeWords = {
  button: "바뀐 내용으로 다시 쓰기",
  intro: "바뀐 앞 단계 내용을 반영해 PRD 전체를 다시 씁니다.",
  doing: "바뀐 앞 단계 내용으로 PRD 전체를 다시 쓰는 중입니다.",
  ...TROUBLE_WORDS,
  guides: { ...TROUBLE_WORDS.guides, unchanged: unchangedGuide(RETRY) },
};

/** 다시 확인이 표시된 PRD 를 바뀐 앞 단계의 내용으로 다시 쓰는 버튼. 앞 단계를 모두 확정해야 켜진다. */
export function RewritePrd({ instance, stage }: SlotProps): ReactNode {
  const why = todoBefore(instance.stages, stage);
  return <RemakeButton work={usePrd()} words={WORDS} why={why} />;
}
