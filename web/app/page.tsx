import { redirect } from "next/navigation";
import { getLogin } from "./login";
import styles from "./page.module.css";
import { Alert } from "./ui/alert";
import { ConnectionAlert } from "./ui/connection-alert";

export default async function Home() {
  const login = await getLogin();
  if (login.state === "logged-out") redirect("/login");
  return (
    <main className={styles.main}>
      <h1 className={styles.title}>내 앱</h1>
      {login.state === "logged-in" && <p className={styles.email}>{login.email}</p>}
      {login.state === "failed" && (
        <Alert title="화면을 불러오지 못했어요">
          <p>잠시 뒤 이 화면을 새로 고쳐 주세요.</p>
        </Alert>
      )}
      {(login.state === "db-down" || login.state === "server-down") && (
        <ConnectionAlert state={login.state} />
      )}
    </main>
  );
}
