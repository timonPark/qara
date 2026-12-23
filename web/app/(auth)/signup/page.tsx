import type { ReactNode } from "react";
import { ButtonLink } from "../../ui/button";
import styles from "../auth.module.css";
import { Connected } from "../connected";
import { SignupForm } from "./signup-form";

/** 회원가입 화면. */
export default function SignupPage(): ReactNode {
  return (
    <>
      <h1 className={styles.title}>회원가입</h1>
      <Connected>
        <SignupForm />
        <ButtonLink href="/login" kind="sub">
          이미 계정이 있어요
        </ButtonLink>
      </Connected>
    </>
  );
}
