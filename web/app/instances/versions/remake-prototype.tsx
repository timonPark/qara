import type { ReactNode } from "react";
import { type MakeWords, RemakeButton } from "./make-button";
import { STALE_SCREEN, unchangedGuide } from "../making/make-trouble-alert";
import { usePrototype } from "./prototype-frame";
import { prototypeTroubleWords } from "./prototype-trouble-words";

const RETRY = "문제정의로 다시 만들기를 다시 눌러 주세요.";

const TROUBLE_WORDS = prototypeTroubleWords(RETRY, STALE_SCREEN);

const WORDS: MakeWords = {
  button: "문제정의로 다시 만들기",
  intro: "지금의 합의로 처음부터 다시 만듭니다. 이미 반영한 피드백도 함께 담습니다.",
  doing: "지금의 합의로 프로토타입을 다시 만드는 중입니다.",
  ...TROUBLE_WORDS,
  guides: { ...TROUBLE_WORDS.guides, unchanged: unchangedGuide(RETRY) },
};

/** 버전이 있는 프로토타입을 지금의 합의로 처음부터 다시 만드는 버튼. */
export function RemakePrototype({ hasDefinition }: { readonly hasDefinition: boolean }): ReactNode {
  const why = hasDefinition ? null : "문제정의 단계에 합의를 하나 이상 남기면 다시 만들 수 있습니다.";
  return <RemakeButton work={usePrototype()} words={WORDS} why={why} />;
}
