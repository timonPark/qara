import { redirect } from "next/navigation";
import type { ReactNode } from "react";
import { getLoginState, type LoginState } from "./login-state";
import styles from "./page.module.css";
import { Alert } from "./ui/alert";
import { ConnectionAlert } from "./ui/connection-alert";

/** 로그인한 뒤의 첫 화면. */
export default async function HomePage(): Promise<ReactNode> {
  const login = await getLoginState();
  if (login.kind === "logged-out") redirect("/signup");
  return (
    <main className={styles.main}>
      <h1 className={styles.title}>내 앱</h1>
      <HomeContent login={login} />
    </main>
  );
}

/** 로그인한 이메일이나, 보여 주지 못하는 이유. */
function HomeContent({ login }: { readonly login: LoginState }): ReactNode {
  switch (login.kind) {
    case "logged-in":
      return <p className={styles.email}>{login.email}</p>;
    case "server-down":
    case "db-down":
      return <ConnectionAlert problem={login.kind} />;
    default:
      return (
        <Alert title="화면을 불러오지 못했어요">
          <p>잠시 뒤 이 화면을 새로 고쳐 주세요.</p>
        </Alert>
      );
  }
}
