import type { ReactNode } from "react";
import { LoggedInOnly } from "./logged-in-only";
import { LogoutButton } from "./logout-button";
import styles from "./page.module.css";
import { AI_SETTINGS_PATH } from "./paths";
import { ButtonLink } from "./ui/button-link";

/** 로그인한 뒤의 첫 화면. */
export default function HomePage(): ReactNode {
  return (
    <main className={styles.main}>
      <LoggedInOnly aboveAlert={<h1 className={styles.title}>내 앱</h1>}>
        {(email) => <HomeHeader email={email} />}
      </LoggedInOnly>
    </main>
  );
}

/** 제목과 로그인한 이메일, 오른쪽에 로그아웃과 AI 설정. */
function HomeHeader({ email }: { readonly email: string }): ReactNode {
  return (
    <header className={styles.header}>
      <div>
        <h1 className={styles.title}>내 앱</h1>
        <p className={styles.email}>{email}</p>
      </div>
      <LogoutButton>
        <ButtonLink href={AI_SETTINGS_PATH}>AI 설정</ButtonLink>
      </LogoutButton>
    </header>
  );
}
