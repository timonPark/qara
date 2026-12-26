import type { ReactNode } from "react";
import { Alert } from "../../ui/alert";
import { Button } from "../../ui/button";
import { FailureAlert } from "../../ui/failure-alert";
import { TaskFailureAlert } from "../../ui/task-failure-alert";
import styles from "./settings.module.css";
import { type CheckState, useCheck } from "./use-check";

const RETRY = "연결 확인을 다시 눌러 주세요.";

/** 버튼 옆에 보일 진행과 결과. 문제는 버튼 아래의 알림이 알린다. */
const STATUS_TEXTS: Readonly<Partial<Record<CheckState["kind"], string>>> = {
  checking: "AI 의 답을 기다리는 중입니다.",
  connected: "✓ 연결됐습니다.",
};

type CheckSectionProps = {
  /** 아직 누를 때가 아닌가. */
  readonly waiting: boolean;
  /** 저장하지 않은 값이 있는가. 있으면 저장된 값으로 확인해 헷갈리게 하지 않고 먼저 알린다. */
  readonly isUnsaved: () => boolean;
  /** 확인하며 안 것이 있다. */
  readonly onNews: (state: CheckState) => void;
};

/** 저장된 연결이 되는지 확인하는 버튼과 결과. */
export function CheckSection({ waiting, isUnsaved, onNews }: CheckSectionProps): ReactNode {
  const { state, check } = useCheck(isUnsaved, onNews);
  const checking = state.kind === "checking";
  return (
    <section className={styles.section}>
      <h2 className={styles.heading}>연결 확인</h2>
      <p className={styles.note}>
        저장한 연결로 짧은 글 하나를 실제로 보내 봅니다. 요금이나 사용량이 조금 듭니다.
      </p>
      <div className={styles.check}>
        <Button onClick={check} busy={checking || waiting}>
          {checking ? "확인하는 중" : "연결 확인"}
        </Button>
        <CheckStatus kind={state.kind} />
      </div>
      <CheckProblem state={state} />
    </section>
  );
}

/** 버튼 옆의 진행과 결과. */
function CheckStatus({ kind }: Pick<CheckState, "kind">): ReactNode {
  return (
    <p role="status" className={styles.status}>
      {STATUS_TEXTS[kind]}
    </p>
  );
}

/** 확인하지 못했거나 연결되지 않은 이유와 할 일. */
function CheckProblem({ state }: { readonly state: CheckState }): ReactNode {
  switch (state.kind) {
    case "unsaved":
      return (
        <Alert title="저장하지 않은 값이 있어요">
          <p>저장을 먼저 누른 뒤 {RETRY}</p>
        </Alert>
      );
    case "failed":
      return <TaskFailureAlert failure={state.failure} linksToSettings={false} />;
    case "refused":
      return <FailureAlert failure={state.failure} title="확인하지 못했어요" retry={RETRY} />;
    default:
      return null;
  }
}
