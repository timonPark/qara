import type { ReactNode } from "react";
import type { StageKind } from "../stages";
import { AgreementList } from "./agreements/agreement-list";
import { AgreementsFrame } from "./agreements/agreements-frame";
import { ConfirmAgreements } from "./confirm/confirm-agreements";
import { ConfirmPrd } from "./confirm/confirm-prd";
import { ConfirmPrototype } from "./confirm/confirm-prototype";
import { TalkWithAi } from "./conversation/talk-with-ai";
import type { OpenedInstance } from "./instances";
import { NotOpenYet } from "./not-open-yet";
import { TrdDeliverable } from "./trd/trd-deliverable";
import { TrdTalk } from "./trd/trd-talk";
import { PrdDeliverable } from "./versions/prd-deliverable";
import { PrdFrame } from "./versions/prd-frame";
import { PrdTalk } from "./versions/prd-talk";
import { PrototypeDeliverable } from "./versions/prototype-deliverable";
import { PrototypeFrame } from "./versions/prototype-frame";
import { PrototypeTalk } from "./versions/prototype-talk";

/** 자리에 끼우는 부품이 받는 것. `stage` 는 지금 연 단계다. */
export type SlotProps = { readonly instance: OpenedInstance; readonly stage: StageKind };

/** 두 자리를 감싸는 부품이 받는 것. */
export type FrameProps = SlotProps & { readonly children: ReactNode };

/** 자리에 끼우는 부품. */
type SlotContent = (props: SlotProps) => ReactNode;

/** 단계 하나의 대화 자리와 결과물 자리에 끼울 것. 없으면 그 자리는 비어 있다. */
type StageSlots = {
  /** 두 자리가 함께 보는 것이 있을 때 둘을 감싼다. */
  readonly Frame?: (props: FrameProps) => ReactNode;
  readonly Conversation?: SlotContent;
  readonly Deliverable?: SlotContent;
  /** 결과물 아래에서 단계를 확정한다. 없으면 아직 확정할 수 없는 단계다. */
  readonly Confirm?: SlotContent;
  /** 확정하면 대화 자리를 치우고 결과물 자리를 화면 전체에 펼치는가. 대화로 돌아가는 `UnfoldingButton` 을 결과물 자리에 함께 둔다. */
  readonly unfoldsWhenConfirmed?: boolean;
  /** 결과물을 나란히 견주는 단계여서 결과물 자리를 더 넓게 두는가. */
  readonly widensDeliverable?: boolean;
};

/** AI 와 대화하며 합의를 남기는 단계에 끼울 것. */
const TALK_AND_AGREE: StageSlots = {
  Frame: AgreementsFrame,
  Conversation: TalkWithAi,
  Deliverable: AgreementList,
};

/** 합의가 있으면 확정할 수 있는 단계에 끼울 것. */
const AGREE_TO_CONFIRM: StageSlots = { ...TALK_AND_AGREE, Confirm: ConfirmAgreements };

/** 프로토타입 단계에 끼울 것. */
const PROTOTYPE: StageSlots = {
  Frame: PrototypeFrame,
  Conversation: PrototypeTalk,
  Deliverable: PrototypeDeliverable,
  Confirm: ConfirmPrototype,
};

/** PRD 단계에 끼울 것. */
const PRD: StageSlots = {
  Frame: PrdFrame,
  Conversation: PrdTalk,
  Deliverable: PrdDeliverable,
  Confirm: ConfirmPrd,
  unfoldsWhenConfirmed: true,
};

/** TRD 단계에 끼울 것. */
const TRD: StageSlots = { Conversation: TrdTalk, Deliverable: TrdDeliverable, widensDeliverable: true };

/** 단계 종류마다 끼울 것. 단계를 만드는 이슈가 자기 것을 넣는다. */
export const STAGE_SLOTS: Readonly<Record<StageKind, StageSlots>> = {
  problem: AGREE_TO_CONFIRM,
  definition: AGREE_TO_CONFIRM,
  prototype: PROTOTYPE,
  prd: PRD,
  trd: TRD,
  design: { Conversation: NotOpenYet },
};
