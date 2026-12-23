import type { ReactNode } from "react";
import styles from "./auth.module.css";
import { Intro } from "./intro";
import { PendingLoginProvider } from "./pending-login";

/** 로그인하기 전의 화면들이 함께 쓰는 틀. */
export default function AuthLayout({ children }: { readonly children: ReactNode }): ReactNode {
  return (
    <div className={styles.frame}>
      <Intro />
      <main className={styles.main}>
        <PendingLoginProvider>{children}</PendingLoginProvider>
      </main>
    </div>
  );
}
