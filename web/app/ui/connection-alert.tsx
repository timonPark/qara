import type { ReactNode } from "react";
import type { ConnectionProblem } from "../connection-problem";
import { Alert } from "./alert";
import styles from "./alert.module.css";

type Remedy = { readonly title: string; readonly command: string };

const REMEDIES: Readonly<Record<ConnectionProblem, Remedy>> = {
  "db-down": {
    title: "DB 에 연결하지 못했어요",
    command: "docker compose up -d --wait",
  },
  "server-down": {
    title: "서버에 연결하지 못했어요",
    command: "scripts/dev-servers.sh start",
  },
};

type ConnectionAlertProps = {
  readonly problem: ConnectionProblem;
  /** 명령을 실행한 뒤 할 일. 새로 고치면 넣은 값을 잃는 화면에서는 다른 말로 바꾼다. */
  readonly nextStep?: string;
};

/** 연결하지 못했다는 것과, 다시 연결하는 명령을 알린다. */
export function ConnectionAlert({
  problem,
  nextStep = "이 화면을 새로 고쳐 주세요.",
}: ConnectionAlertProps): ReactNode {
  const { title, command } = REMEDIES[problem];
  return (
    <Alert title={title}>
      <p>터미널을 열고 qara 폴더에서 아래 명령을 실행한 뒤, {nextStep}</p>
      <code className={styles.command}>{command}</code>
    </Alert>
  );
}
