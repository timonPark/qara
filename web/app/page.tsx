import { ConnectionAlert } from "./connection-alert";
import { getConnectionState } from "./health";
import styles from "./page.module.css";

export default async function Home() {
  const state = await getConnectionState();
  return (
    <main className={styles.main}>
      <h1 className={styles.title}>qara</h1>
      {state === "ok" ? <p>서버와 DB 가 연결됐어요</p> : <ConnectionAlert state={state} />}
    </main>
  );
}
