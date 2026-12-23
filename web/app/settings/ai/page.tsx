import { redirect } from "next/navigation";
import type { ReactNode } from "react";
import { LoggedInOnly } from "../../logged-in-only";
import { askAsVisitor } from "../../login-state";
import { HOME_PATH, LOGIN_PATH } from "../../paths";
import { ButtonLink } from "../../ui/button-link";
import { UnknownLoginAlert } from "../../ui/unknown-login-alert";
import type { AiSettings } from "./settings";
import styles from "./settings.module.css";
import { SettingsEditor } from "./settings-editor";

/** AI 설정 화면. */
export default function AiSettingsPage(): ReactNode {
  return (
    <main className={styles.main}>
      <div className={styles.back}>
        <ButtonLink href={HOME_PATH}>돌아가기</ButtonLink>
      </div>
      <h1 className={styles.title}>AI 설정</h1>
      <p className={styles.intro}>여기서 고른 AI가 모든 인스턴스의 대화와 문서 작성에 쓰입니다.</p>
      <LoggedInOnly>{() => <SavedSettings />}</LoggedInOnly>
    </main>
  );
}

/** 저장된 설정을 읽어 고칠 수 있게 보여 준다. */
async function SavedSettings(): Promise<ReactNode> {
  const asked = await askAsVisitor<AiSettings>("/ai/settings");
  if (asked.kind === "logged-out") redirect(LOGIN_PATH);
  if (asked.kind !== "ok") return <UnknownLoginAlert problem={asked.kind} />;
  return <SettingsEditor initial={asked.value} />;
}
