import type { ReactNode } from "react";
import { ButtonLink } from "../../ui/button";
import styles from "../auth.module.css";
import { Connected } from "../connected";

/** 로그인 화면. 이메일과 비밀번호 입력창은 로그인 이슈(#9)가 더한다. */
export default function LoginPage(): ReactNode {
  return (
    <>
      <h1 className={styles.title}>로그인</h1>
      <Connected>
        <ButtonLink href="/signup" kind="main">
          회원가입
        </ButtonLink>
      </Connected>
    </>
  );
}
