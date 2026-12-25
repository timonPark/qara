"use client";

import Link from "next/link";
import type { ReactNode, Ref } from "react";
import { instancePath } from "../paths";
import { STAGE_NAMES, type StageKind, STATE_NAMES } from "../stages";
import type { StageStatus } from "./instances";
import styles from "./stage-bar.module.css";
import { moveFocusTo, useMovedFocus } from "./use-moved-focus";

type StageBarProps = {
  readonly instanceId: number;
  readonly stages: readonly StageStatus[];
  /** 지금 연 단계. */
  readonly opened: StageKind;
};

/** 여섯 단계의 이름과 상태. 누르면 대기 단계도 열린다. */
export function StageBar({ instanceId, stages, opened }: StageBarProps): ReactNode {
  const openedLink = useMovedFocus(opened);
  return (
    <nav aria-label="단계">
      <ol className={styles.bar}>
        {stages.map((stage) => (
          <li key={stage.kind}>
            <StageLink
              stage={stage}
              path={instancePath(instanceId, stage.kind)}
              openedRef={stage.kind === opened ? openedLink : undefined}
            />
          </li>
        ))}
      </ol>
    </nav>
  );
}

type StageLinkProps = {
  readonly stage: StageStatus;
  readonly path: string;
  /** 지금 연 단계에만 있다. */
  readonly openedRef?: Ref<HTMLAnchorElement>;
};

/** 단계 하나. 상태는 막대의 모양과 글자로 함께 알린다. */
function StageLink({ stage: { kind, state }, path, openedRef }: StageLinkProps): ReactNode {
  return (
    <Link
      ref={openedRef}
      href={path}
      aria-current={openedRef ? "step" : undefined}
      className={`${styles.stage} ${styles[state]}`}
      onNavigate={openedRef ? undefined : () => moveFocusTo(kind)}
    >
      <span className={styles.name}>{STAGE_NAMES[kind]}</span>
      <span className={styles.state}>{STATE_NAMES[state]}</span>
    </Link>
  );
}
