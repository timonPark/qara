import type { ReactNode } from "react";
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
      </Connected>
    </>
  );
}
