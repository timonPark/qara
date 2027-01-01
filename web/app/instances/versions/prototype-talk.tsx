"use client";

import { type ReactNode, useMemo } from "react";
import { Conversation, OpeningStatus } from "../conversation/conversation";
import { askForAnswer, sendMessage, type TalkNotice } from "../conversation/talk-api";
import type { Handling } from "../conversation/use-conversation";
import type { SlotProps } from "../stage-slots";
import { usePrototype } from "./prototype-frame";

/** 버전이 생긴 뒤의 입력창 안내. */
const FEEDBACK_GUIDE = {
  placeholder: "고칠 점을 말해 주세요",
  hint: "보낸 말을 반영해 새 버전을 만듭니다.",
};

/**
 * 프로토타입 단계의 대화 자리. 버전이 생기면 대화에 남은 AI 의 말도 보인다. 만드는 동안에는 말을 보낼 수 없다.
 * 보낸 말이 어디로 갈지는 버전이 있는지에 달려 있어, 버전을 읽은 뒤에 보인다.
 */
export function PrototypeTalk({ instance, stage }: SlotProps): ReactNode {
  const { reading, revision, making, setTalking, setEndsWithMine } = usePrototype();
  const hasVersion = reading.kind === "read" && reading.versions.length > 0;
  const handling = useHandling(hasVersion);
  if (reading.kind === "reading") return <OpeningStatus />;
  const paused = making === null ? null : "프로토타입을 만드는 동안에는 말을 보낼 수 없습니다.";
  return (
    <Conversation
      instanceId={instance.id}
      {...{ stage, handling, revision, paused }}
      guide={hasVersion ? FEEDBACK_GUIDE : undefined}
      onAnswering={setTalking}
      onEndsWithMine={setEndsWithMine}
    />
  );
}

/** 보낸 말의 처리. 버전이 없으면 AI 에 묻고, 하나라도 있으면 피드백으로 받아 새 버전을 만든다. */
function useHandling(hasVersion: boolean): Handling {
  const { giveFeedback, readAgain } = usePrototype();
  return useMemo<Handling>(() => {
    if (hasVersion) return { say: giveFeedback };
    return {
      say: (...said) => noticingVersions(sendMessage(...said), readAgain),
      answerLast: (...asked) => noticingVersions(askForAnswer(...asked), readAgain),
    };
  }, [hasVersion, giveFeedback, readAgain]);
}

/** AI 와 대화하려다 다른 창에서 버전이 생긴 것을 알게 되면, 버전을 다시 읽어 피드백을 받는 화면으로 바꾼다. */
async function* noticingVersions(
  notices: AsyncIterable<TalkNotice>,
  readAgain: () => Promise<void>,
): AsyncGenerator<TalkNotice> {
  for await (const notice of notices) {
    if (notice.event === "refused" && notice.data === "has-versions") await readAgain();
    yield notice;
  }
}
