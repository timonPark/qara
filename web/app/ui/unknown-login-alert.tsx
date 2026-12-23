import type { ReactNode } from "react";
import type { UnknownLogin } from "../login-state";
import { Alert } from "./alert";
import { ConnectionAlert } from "./connection-alert";

/** 로그인했는지 알지 못해 화면을 보여 주지 못하는 이유와 할 일. */
export function UnknownLoginAlert({ problem }: { readonly problem: UnknownLogin }): ReactNode {
  if (problem !== "unknown") return <ConnectionAlert problem={problem} />;
  return (
    <Alert title="화면을 불러오지 못했어요">
      <p>잠시 뒤 이 화면을 새로 고쳐 주세요.</p>
    </Alert>
  );
}
