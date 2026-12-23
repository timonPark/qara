import styles from "./connection-alert.module.css";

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

export function ConnectionAlert({ state }: { state: keyof typeof MESSAGES }) {
  const { title, command } = MESSAGES[state];
  return (
    <div role="alert" className={styles.alert}>
      <p className={styles.title}>{title}</p>
      <p>터미널을 열고 qara 폴더에서 아래 명령을 실행한 뒤, 이 화면을 새로 고쳐 주세요.</p>
      <code className={styles.command}>{command}</code>
    </div>
  );
}
