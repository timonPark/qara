import type { ReactNode } from "react";
import type { FailureGuide } from "../../ui/failure-guides";
import { MakeButton, type MakeWords } from "./make-button";
import { usePrototype } from "./prototype-frame";

/** 온전한 문서가 오지 않았다. 형식이 틀린 것과 길이 한도에 걸린 것은 할 일이 같다. */
const CUT: FailureGuide = {
  title: "프로토타입이 끝까지 오지 않았어요",
  todo: "AI 의 답이 온전한 화면이 아니라 저장하지 않았습니다. 프로토타입 만들기를 다시 눌러 주세요.",
};

const WORDS: MakeWords = {
  button: "프로토타입 만들기",
  intro: "문제정의에서 합의한 것으로 눌러 볼 수 있는 화면을 만듭니다.",
  doing: "프로토타입을 만드는 중입니다.",
  guides: { bad_format: CUT, truncated: CUT },
  notReady: "문제정의에 합의가 없어 만들지 못했어요",
  notMade: "프로토타입을 만들지 못했어요",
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
  return <MakeButton making={prototype} words={WORDS} why={why} />;
}
