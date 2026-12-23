import type { ReactNode } from "react";
import { LOGIN_PATH } from "../../paths";
import { ButtonLink } from "../../ui/button-link";
import styles from "../auth.module.css";
import { LoggedOutOnly } from "../logged-out-only";
import { ResetPassword } from "./reset-password";

/** 비밀번호 초기화 화면. */
export default function ResetPasswordPage(): ReactNode {
  return (
    <>
      <h1 className={styles.title}>비밀번호 초기화</h1>
      <LoggedOutOnly>
        <ResetPassword />
        <div className={styles.links}>
          <ButtonLink href={LOGIN_PATH}>로그인으로 돌아가기</ButtonLink>
        </div>
      </LoggedOutOnly>
    </>
  );
}
