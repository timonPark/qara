"use client";

import type { ReactNode } from "react";
import { Conversation } from "../conversation/conversation";
import { sendMessage } from "../conversation/talk-api";
import type { Handling } from "../conversation/use-conversation";
import type { SlotProps } from "../stage-slots";
import { usePrd } from "./prd-frame";
import type { PrdVersions } from "./use-prd-versions";

/** 입력창이 없어 아직 불리지 않는다. 피드백을 받는 이슈가 자기 처리로 바꾼다. */
const HANDLING: Handling = { say: sendMessage };

/** 아직 말을 보낼 수 없는 까닭. PRD 단계의 말은 피드백이라, 고칠 PRD 가 있어야 한다. */
function closedWhy({ reading, written }: PrdVersions): string {
  if (reading.kind === "failed") return "PRD 를 불러오지 못해 말을 보낼 수 없습니다.";
  if (reading.kind === "reading") return "PRD 를 불러오는 중입니다.";
  if (written !== null) return "PRD 를 쓰는 동안에는 말을 보낼 수 없습니다.";
  return reading.latest === null
    ? "PRD 를 먼저 써 주세요. 고칠 점은 PRD 가 나온 뒤에 말할 수 있습니다."
    : "고칠 점을 받아 PRD 를 다시 쓰는 것은 아직 할 수 없습니다.";
}

/** PRD 단계의 대화 자리. 버전이 생기면 대화에 남은 AI 의 말도 보인다. */
export function PrdTalk({ instance, stage }: SlotProps): ReactNode {
  const prd = usePrd();
  return (
    <Conversation
      instanceId={instance.id}
      stage={stage}
      handling={HANDLING}
      revision={prd.revision}
      closed={closedWhy(prd)}
    />
  );
}
