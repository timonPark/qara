import type { ReactNode } from "react";
import { LOGIN_PATH } from "../../paths";
import { ButtonLink } from "../../ui/button-link";
import styles from "../auth.module.css";
import { LoggedOutOnly } from "../logged-out-only";
import { SignupForm } from "./signup-form";

/** 회원가입 화면. */
export default function SignupPage(): ReactNode {
  return (
    <>
      <h1 className={styles.title}>회원가입</h1>
      <LoggedOutOnly>
        <SignupForm />
        <div className={styles.links}>
          <ButtonLink href={LOGIN_PATH}>이미 계정이 있어요</ButtonLink>
        </div>
      </LoggedOutOnly>
    </>
  );
}
