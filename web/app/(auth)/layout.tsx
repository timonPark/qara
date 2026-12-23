import type { ReactNode } from "react";
import styles from "./auth.module.css";
import { PendingLoginProvider } from "./pending-login";

export default function AuthLayout({ children }: { children: ReactNode }) {
  return (
    <main className={styles.main}>
      <PendingLoginProvider>{children}</PendingLoginProvider>
    </main>
  );
}
