import type { ReactNode } from "react";
import { MakeButton, type MakeWords } from "./make-button";
import { STALE_SCREEN } from "../making/make-trouble-alert";
import { usePrototype } from "./prototype-frame";
import { prototypeTroubleWords } from "./prototype-trouble-words";

const WORDS: MakeWords = {
  button: "프로토타입 만들기",
  intro: "문제정의에서 합의한 것으로 눌러 볼 수 있는 화면을 만듭니다.",
  doing: "프로토타입을 만드는 중입니다.",
  ...prototypeTroubleWords("프로토타입 만들기를 다시 눌러 주세요.", STALE_SCREEN),
};

/** 지금 만들 수 없는 까닭. 만들 수 있으면 없다. */
function blockedWhy(hasDefinition: boolean, talking: boolean): string | null {
  if (!hasDefinition) return "문제정의 단계에 합의를 하나 이상 남기면 만들 수 있습니다.";
  return talking ? "AI 의 답을 다 받은 뒤에 만들 수 있습니다." : null;
}

/** 프로토타입의 첫 버전을 만드는 버튼. */
export function MakeFirst({ hasDefinition }: { readonly hasDefinition: boolean }): ReactNode {
  const prototype = usePrototype();
  const why = blockedWhy(hasDefinition, prototype.talking);
  return <MakeButton work={prototype} words={WORDS} why={why} />;
}
