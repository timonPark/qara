import type { ReactNode } from "react";
import { RESET_PASSWORD_PATH, SIGNUP_PATH } from "../../paths";
import { ButtonLink } from "../../ui/button-link";
import styles from "../auth.module.css";
import { LoggedOutOnly } from "../logged-out-only";
import { LoginForm } from "./login-form";

/** 로그인 화면. */
export default function LoginPage(): ReactNode {
  return (
    <>
      <h1 className={styles.title}>로그인</h1>
      <LoggedOutOnly>
        <LoginForm />
        <div className={styles.links}>
          <ButtonLink href={RESET_PASSWORD_PATH}>비밀번호를 잊었어요</ButtonLink>
          <ButtonLink href={SIGNUP_PATH}>회원가입</ButtonLink>
        </div>
      </LoggedOutOnly>
    </>
  );
}
