import { redirect } from "next/navigation";
import type { ReactNode } from "react";
import { HomeHeader } from "./home-header";
import { InstanceList } from "./instances/instance-list";
import type { ListedInstance } from "./instances/instances";
import { LoggedInOnly } from "./logged-in-only";
import { askAsVisitor } from "./login-state";
import styles from "./page.module.css";
import { LOGIN_PATH } from "./paths";
import { UnknownLoginAlert } from "./ui/unknown-login-alert";

/** 로그인한 뒤의 첫 화면. */
export default function HomePage(): ReactNode {
  return (
    <main className={styles.main}>
      <LoggedInOnly aboveAlert={<h1 className={styles.title}>내 앱</h1>}>
        {(email) => (
          <>
            <HomeHeader email={email} />
            <MyInstances />
          </>
        )}
      </LoggedInOnly>
    </main>
  );
}

/** 내 인스턴스를 읽어 목록으로 보여 준다. */
async function MyInstances(): Promise<ReactNode> {
  const asked = await askAsVisitor<readonly ListedInstance[]>("/instances");
  if (asked.kind === "logged-out") redirect(LOGIN_PATH);
  if (asked.kind !== "ok") return <UnknownLoginAlert problem={asked.kind} />;
  return <InstanceList instances={asked.value} />;
}
