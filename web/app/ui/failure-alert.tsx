import type { ReactNode } from "react";
import { isConnectionProblem } from "../connection-problem";
import type { Failure } from "../failure";
import { Alert } from "./alert";
import { ConnectionAlert } from "./connection-alert";

type FailureAlertProps = {
  readonly failure: Failure;
  readonly title: string;
  /** 다시 해 보는 방법. 예: "가입하기를 다시 눌러 주세요." */
  readonly retry: string;
};

/** 폼을 보내지 못한 이유와 할 일. 넣은 값을 잃지 않게 새로 고치라고 하지 않는다. */
export function FailureAlert({ failure, title, retry }: FailureAlertProps): ReactNode {
  if (isConnectionProblem(failure)) return <ConnectionAlert problem={failure} nextStep={retry} />;
  return (
    <Alert title={title}>
      <p>잠시 뒤 {retry}</p>
    </Alert>
  );
}
