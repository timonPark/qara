import type { ReactNode } from "react";
import type { TaskFailure } from "../notices";
import { Alert } from "./alert";
import { guideFor, type OwnGuides } from "./failure-guides";

type TaskFailureAlertProps = {
  readonly failure: TaskFailure;
  /** 공통 안내에 없거나, 이 화면에서 다르게 알릴 안내. */
  readonly ownGuides?: OwnGuides;
};

/** AI 를 쓰는 작업이 실패한 이유와 할 일. */
export function TaskFailureAlert({ failure, ownGuides }: TaskFailureAlertProps): ReactNode {
  const { title, todo } = guideFor(failure, ownGuides);
  return (
    <Alert title={title}>
      <p>{todo}</p>
    </Alert>
  );
}
