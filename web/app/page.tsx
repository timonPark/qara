import { redirect } from "next/navigation";
import type { ReactNode } from "react";
import { getLoginState } from "./login-state";
import { LogoutButton } from "./logout-button";
import styles from "./page.module.css";
import { LOGIN_PATH } from "./paths";
import { UnknownLoginAlert } from "./ui/unknown-login-alert";

/** 로그인한 뒤의 첫 화면. */
export default async function HomePage(): Promise<ReactNode> {
  const login = await getLoginState();
  if (login.kind === "logged-out") redirect(LOGIN_PATH);
  return (
    <main className={styles.main}>
      {login.kind === "logged-in" ? (
        <HomeHeader email={login.email} />
      ) : (
        <>
          <h1 className={styles.title}>내 앱</h1>
          <UnknownLoginAlert problem={login.kind} />
        </>
      )}
    </main>
  );
}

/** 제목과 로그인한 이메일, 오른쪽에 로그아웃. */
function HomeHeader({ email }: { readonly email: string }): ReactNode {
  return (
    <header className={styles.header}>
      <div>
        <h1 className={styles.title}>내 앱</h1>
        <p className={styles.email}>{email}</p>
      </div>
      <LogoutButton />
    </header>
  );
}
