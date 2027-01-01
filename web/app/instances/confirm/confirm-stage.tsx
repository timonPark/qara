"use client";

import { type ReactNode, useId } from "react";
import type { Failure } from "../../failure";
import { STAGE_NAMES, type StageKind } from "../../stages";
import { Alert } from "../../ui/alert";
import { Button } from "../../ui/button";
import { FailureAlert } from "../../ui/failure-alert";
import type { OpenedInstance } from "../instances";
import styles from "./confirm.module.css";
import { type Confirming, useConfirm } from "./use-confirm";

type ConfirmStageProps = Confirming & {
  /** 이 단계의 조건이 채워지지 않았을 때 할 일. 채워졌으면 없다. */
  readonly todo: string | null;
};

/** 앞 단계 가운데 먼저 확정할 것이 있으면 그 할 일. 다시 확인이 표시된 앞 단계도 다시 확정해야 한다. */
export function todoBefore(stages: OpenedInstance["stages"], opened: StageKind): string | null {
  const earlier = stages.slice(0, stages.findIndex(({ kind }) => kind === opened));
  const first = earlier.find(({ state }) => state !== "confirmed");
  return first ? `먼저 ${STAGE_NAMES[first.kind]} 단계를 확정해 주세요.` : null;
}

/** 연 단계의 확정. 확정한 단계면 그렇다고 알리고, 아니면 확정하는 버튼을 둔다. */
export function ConfirmStage(props: ConfirmStageProps): ReactNode {
  const { instance, stage } = props;
  const opened = instance.stages.find(({ kind }) => kind === stage);
  if (opened?.state !== "confirmed") return <ConfirmButton {...props} />;
  return (
    <p className={styles.confirmed}>
      <span aria-hidden="true">✓ </span>확정한 단계입니다. 바꾸면 이미 해 둔 뒤 단계에 다시 확인이 표시됩니다.
    </p>
  );
}

/** 단계를 확정하는 버튼과, 꺼져 있을 때 할 일. 작업 화면의 대표 버튼이다. */
function ConfirmButton({ todo: ownTodo, ...props }: ConfirmStageProps): ReactNode {
  const { instance, stage } = props;
  const { busy, failure, confirm } = useConfirm(props);
  const todoId = useId();
  const todo = todoBefore(instance.stages, stage) ?? ownTodo;
  const blockedBy = todo === null ? undefined : todoId;
  return (
    <div className={styles.confirm}>
      <Button kind="main" busy={busy} blockedBy={blockedBy} onClick={confirm}>
        {STAGE_NAMES[stage]} 확정하기
      </Button>
      {todo !== null && <p id={todoId} className={styles.todo}>{todo}</p>}
      {failure && <NotConfirmedAlert failure={failure} />}
    </div>
  );
}

/** 확정하지 못한 이유와 할 일. 켜진 버튼이 규칙으로 거절됐으면 이 화면이 옛것이다. */
function NotConfirmedAlert({ failure }: { readonly failure: Failure }): ReactNode {
  if (failure === "earlier-not-confirmed" || failure === "not-ready") {
    return (
      <Alert title="다른 창에서 바뀐 내용이 있어 확정하지 못했어요">
        <p>화면을 새로 고쳐 주세요.</p>
      </Alert>
    );
  }
  const title = "단계를 확정하지 못했어요";
  return <FailureAlert failure={failure} title={title} retry="확정하기를 다시 눌러 주세요." />;
}
