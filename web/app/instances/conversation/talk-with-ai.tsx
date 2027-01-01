"use client";

import type { ReactNode } from "react";
import type { SlotProps } from "../stage-slots";
import { Conversation } from "./conversation";
import { askForAnswer, sendMessage } from "./talk-api";
import type { Handling } from "./use-conversation";

/** 보낸 말을 바로 AI 에 묻는다. */
export const ASK_AI: Handling = { say: sendMessage, answerLast: askForAnswer };

/** AI 와 말로만 대화하는 단계의 대화 자리. */
export function TalkWithAi({ instance, stage }: SlotProps): ReactNode {
  return <Conversation instanceId={instance.id} stage={stage} handling={ASK_AI} />;
}
