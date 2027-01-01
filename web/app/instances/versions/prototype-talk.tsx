"use client";

import type { ReactNode } from "react";
import { Conversation } from "../conversation/conversation";
import { ASK_AI } from "../conversation/talk-with-ai";
import type { SlotProps } from "../stage-slots";
import { usePrototype } from "./prototype-frame";

/** 프로토타입 단계의 대화 자리. 버전이 생기면 대화에 남은 AI 의 말도 보인다. 만드는 동안에는 말을 보낼 수 없다. */
export function PrototypeTalk({ instance, stage }: SlotProps): ReactNode {
  const { revision, written, setTalking } = usePrototype();
  const paused = written === null ? null : "프로토타입을 만드는 동안에는 말을 보낼 수 없습니다.";
  return (
    <Conversation
      instanceId={instance.id}
      stage={stage}
      handling={ASK_AI}
      revision={revision}
      paused={paused}
      onAnswering={setTalking}
    />
  );
}
