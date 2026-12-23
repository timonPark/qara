import type { ReactNode } from "react";
import { LOGIN_PATH } from "../../paths";
import { ButtonLink } from "../../ui/button-link";
import styles from "../auth.module.css";
import { LoggedOutOnly } from "../logged-out-only";
import { ResetPasswordForm } from "./reset-password-form";

/** 비밀번호 초기화 화면. */
export default function ResetPasswordPage(): ReactNode {
  return (
    <>
      <h1 className={styles.title}>비밀번호 초기화</h1>
      <LoggedOutOnly>
        <ResetPasswordForm />
        <div className={styles.links}>
          <ButtonLink href={LOGIN_PATH}>로그인으로 돌아가기</ButtonLink>
        </div>
        <p className={styles.note}>
          복구 코드까지 잃었다면 터미널 명령으로 비밀번호를 초기화할 수 있습니다.
        </p>
      </LoggedOutOnly>
    </>
  );
}
