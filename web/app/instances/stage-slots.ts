import type { ReactNode } from "react";
import type { StageKind } from "../stages";
import { TalkWithAi } from "./conversation/talk-with-ai";
import type { OpenedInstance } from "./instances";
import { NotOpenYet } from "./not-open-yet";

/** 자리에 끼우는 부품이 받는 것. `stage` 는 지금 연 단계다. */
export type SlotProps = { readonly instance: OpenedInstance; readonly stage: StageKind };

/** 자리에 끼우는 부품. */
type SlotContent = (props: SlotProps) => ReactNode;

/** 단계 하나의 대화 자리와 결과물 자리에 끼울 것. 없으면 그 자리는 비어 있다. */
type StageSlots = { readonly Conversation?: SlotContent; readonly Deliverable?: SlotContent };

/** 단계 종류마다 끼울 것. 단계를 만드는 이슈가 자기 것을 넣는다. */
export const STAGE_SLOTS: Readonly<Record<StageKind, StageSlots>> = {
  problem: { Conversation: TalkWithAi },
  definition: { Conversation: TalkWithAi },
  prototype: { Conversation: NotOpenYet },
  prd: { Conversation: NotOpenYet },
  trd: { Conversation: NotOpenYet },
  design: { Conversation: NotOpenYet },
};
