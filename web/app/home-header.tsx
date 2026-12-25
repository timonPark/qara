"use client";

import { type ReactNode, useState } from "react";
import { NewInstanceForm } from "./instances/new-instance-form";
import { LogoutButton } from "./logout-button";
import styles from "./page.module.css";
import { AI_SETTINGS_PATH } from "./paths";
import { Button } from "./ui/button";
import { ButtonLink } from "./ui/button-link";

/** 새 인스턴스의 폼이 열려 있는가. 취소했으면 초점이 여는 버튼으로 돌아간다. */
type FormState = "closed" | "open" | "cancelled";

/** 제목과 로그인한 이메일, 오른쪽에 버튼들, 그 아래에 새 인스턴스의 폼. */
export function HomeHeader({ email }: { readonly email: string }): ReactNode {
  const [form, setForm] = useState<FormState>("closed");
  return (
    <>
      <header className={styles.header}>
        <Title email={email} />
        <LogoutButton>
          <ButtonLink href={AI_SETTINGS_PATH}>AI 설정</ButtonLink>
          {form !== "open" && (
            <Button kind="main" autoFocus={form === "cancelled"} onClick={() => setForm("open")}>
              새 인스턴스
            </Button>
          )}
        </LogoutButton>
      </header>
      {form === "open" && <NewInstanceForm onCancel={() => setForm("cancelled")} />}
    </>
  );
}

/** 화면의 제목과 로그인한 이메일. */
function Title({ email }: { readonly email: string }): ReactNode {
  return (
    <div>
      <h1 className={styles.title}>내 앱</h1>
      <p className={styles.email}>{email}</p>
    </div>
  );
}
