import type { ConnectionProblem } from "../health";
import { Alert } from "./alert";
import styles from "./alert.module.css";

const MESSAGES = {
  "db-down": {
    title: "DB 에 연결하지 못했어요",
    command: "docker compose up -d --wait",
  },
  "server-down": {
    title: "서버에 연결하지 못했어요",
    command: "scripts/dev-servers.sh start",
  },
};

/** `next` 는 명령을 실행한 뒤 할 일이다. 새로 고치면 넣은 값을 잃는 화면에서는 다른 말로 바꾼다. */
export function ConnectionAlert({
  state,
  next = "이 화면을 새로 고쳐 주세요",
}: {
  state: ConnectionProblem;
  next?: string;
}) {
  const { title, command } = MESSAGES[state];
  return (
    <Alert title={title}>
      <p>터미널을 열고 qara 폴더에서 아래 명령을 실행한 뒤, {next}.</p>
      <code className={styles.command}>{command}</code>
    </Alert>
  );
}
