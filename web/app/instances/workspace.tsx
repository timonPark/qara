import type { ReactNode } from "react";
import { AI_SETTINGS_PATH, HOME_PATH } from "../paths";
import { STAGE_NAMES, type StageKind } from "../stages";
import { ButtonLink } from "../ui/button-link";
import { type OpenedInstance, stageIn } from "./instances";
import { AftermathFrame } from "./recheck/aftermath-frame";
import { RecheckGuide } from "./recheck/recheck-guide";
import { StageBar } from "./stage-bar";
import { type FrameProps, STAGE_SLOTS } from "./stage-slots";
import { UnfoldingSlots } from "./unfolding";
import styles from "./workspace.module.css";

type WorkspaceProps = {
  readonly instance: OpenedInstance;
  /** 지금 연 단계. */
  readonly stage: StageKind;
};

/** 인스턴스의 이름, 단계 막대, 다시 확인의 안내, 연 단계의 내용. */
export function Workspace({ instance, stage }: WorkspaceProps): ReactNode {
  const opened = stageIn(instance, stage);
  return (
    <>
      <WorkspaceHeader name={instance.name} />
      <StageBar instanceId={instance.id} stages={instance.stages} opened={stage} />
      <RecheckGuide stages={instance.stages} opened={stage} />
      <AftermathFrame key={stage} stage={stage} awaitsRecheck={opened?.state === "recheck"}>
        <StageContent instance={instance} stage={stage} />
      </AftermathFrame>
    </>
  );
}

/** 연 단계의 대화 자리와 결과물 자리. */
function StageContent({ instance, stage }: WorkspaceProps): ReactNode {
  const { Frame = Unframed, Conversation, Deliverable, Confirm, widensDeliverable } = STAGE_SLOTS[stage];
  const confirmedAt = unfoldedSince(instance, stage);
  return (
    <Frame instance={instance} stage={stage}>
      <UnfoldingSlots confirmedAt={confirmedAt} isWide={widensDeliverable}>
        <Slot title={`${STAGE_NAMES[stage]} 대화`}>
          {Conversation && <Conversation instance={instance} stage={stage} />}
        </Slot>
        <Slot title={`${STAGE_NAMES[stage]} 결과물`}>
          {Deliverable && <Deliverable instance={instance} stage={stage} />}
          {Confirm && <Confirm instance={instance} stage={stage} />}
        </Slot>
      </UnfoldingSlots>
    </Frame>
  );
}

/** 결과물을 화면 전체에 펼치는 단계면, 그것을 확정한 시각. 다시 확인이 표시되면 대화로 고쳐야 하므로 펼치지 않는다. */
function unfoldedSince(instance: OpenedInstance, stage: StageKind): string | null {
  const opened = stageIn(instance, stage);
  const unfolds = STAGE_SLOTS[stage].unfoldsWhenConfirmed && opened?.state === "confirmed";
  return unfolds ? opened.confirmed_at : null;
}

/** 두 자리가 함께 보는 것이 없는 단계. */
function Unframed({ children }: FrameProps): ReactNode {
  return children;
}

/** 인스턴스의 이름과, 목록과 AI 설정으로 가는 길. */
function WorkspaceHeader({ name }: { readonly name: string }): ReactNode {
  return (
    <header className={styles.header}>
      <ButtonLink href={HOME_PATH}>목록으로</ButtonLink>
      <h1 className={styles.title}>{name}</h1>
      <ButtonLink href={AI_SETTINGS_PATH}>AI 설정</ButtonLink>
    </header>
  );
}

type SlotProps = { readonly title: string; readonly children: ReactNode };

/** 단계의 내용을 끼우는 자리 하나. */
function Slot({ title, children }: SlotProps): ReactNode {
  return (
    <section aria-label={title} className={styles.slot}>
      <h2 className={styles.heading}>{title}</h2>
      {children}
    </section>
  );
}
