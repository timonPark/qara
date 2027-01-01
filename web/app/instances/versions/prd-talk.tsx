"use client";

import { type ReactNode, useMemo } from "react";
import { Conversation } from "../conversation/conversation";
import type { Handling } from "../conversation/use-conversation";
import type { SlotProps } from "../stage-slots";
import { usePrd } from "./prd-frame";
import type { PrdVersions } from "./use-prd-versions";

/** 입력창 안내. 이전 버전을 보는 동안 보낸 말도 최신 버전에 반영된다. */
const FEEDBACK_GUIDE = {
  placeholder: "고칠 점을 말해 주세요",
  hint: "보낸 말을 최신 버전에 반영해 PRD 전체를 다시 씁니다.",
};

/** 쓰는 동안의 안내. */
const WRITING = "PRD 를 쓰는 동안에는 말을 보낼 수 없습니다.";

/** 지금 말을 보낼 수 없는 까닭. 다시 읽지 못했을 때도 적던 말을 잃지 않게 입력창은 남긴다. */
function pausedWhy({ reading, making }: PrdVersions): string | null {
  if (reading.kind === "failed") return "PRD 를 불러오지 못해 말을 보낼 수 없습니다.";
  return making === null ? null : WRITING;
}

/** 입력창을 두지 않는 까닭. PRD 단계의 말은 피드백이라, 고칠 PRD 가 있어야 한다. 있으면 까닭도 없다. */
function closedWhy({ reading, making }: PrdVersions): string | undefined {
  if (reading.kind === "failed") return undefined;
  if (reading.kind === "reading") return "PRD 를 불러오는 중입니다.";
  if (reading.latest !== null) return undefined;
  return making === null
    ? "PRD 를 먼저 써 주세요. 고칠 점은 PRD 가 나온 뒤에 말할 수 있습니다."
    : WRITING;
}

/** PRD 단계의 대화 자리. PRD 가 있으면 보낸 말을 피드백으로 받아 다시 쓴다. 버전이 생기면 대화에 남은 AI 의 말도 보인다. */
export function PrdTalk({ instance, stage }: SlotProps): ReactNode {
  const prd = usePrd();
  const { revision, giveFeedback, setEndsWithMine } = prd;
  const handling = useMemo<Handling>(() => ({ say: giveFeedback }), [giveFeedback]);
  const closed = closedWhy(prd);
  const paused = closed === undefined ? pausedWhy(prd) : null;
  return (
    <Conversation
      instanceId={instance.id}
      {...{ stage, handling, revision, paused, closed }}
      guide={FEEDBACK_GUIDE}
      onEndsWithMine={setEndsWithMine}
    />
  );
}
