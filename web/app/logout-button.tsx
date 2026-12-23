"use client";

import type { ReactNode } from "react";
import { logOut } from "./auth-api";
import type { Failure } from "./failure";
import { openFresh } from "./open-fresh";
import styles from "./page.module.css";
import { LOGIN_PATH } from "./paths";
import { SubmitButton } from "./ui/button";
import { FailureAlert } from "./ui/failure-alert";
import { useSubmit } from "./ui/use-submit";

/** 로그아웃하고 로그인 화면을 연다. 막혔으면 이유를 돌려준다. */
async function leave(): Promise<Failure | null> {
  const result = await logOut();
  if (!result.ok) return result.failure;
  openFresh(LOGIN_PATH);
  return null;
}

/** 로그아웃 버튼과 그 옆에 놓을 것(children). 막히면 제목 줄 아래에 알린다. */
export function LogoutButton({ children }: { readonly children: ReactNode }): ReactNode {
  const { busy, problem, onSubmit } = useSubmit(leave);
  return (
    <>
      <div className={styles.actions}>
        <form method="post" onSubmit={onSubmit}>
          <SubmitButton kind="plain" busy={busy} busyLabel="로그아웃하는 중">
            로그아웃
          </SubmitButton>
        </form>
        {children}
      </div>
      <LogoutFailure failure={problem} />
    </>
  );
}

/** 로그아웃하지 못한 이유와 할 일. */
function LogoutFailure({ failure }: { readonly failure: Failure | null }): ReactNode {
  if (failure === null) return null;
  const retry = "로그아웃을 다시 눌러 주세요.";
  return (
    <div className={styles.failure}>
      <FailureAlert failure={failure} title="로그아웃하지 못했어요" retry={retry} />
    </div>
  );
}
