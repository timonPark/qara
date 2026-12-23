"use client";

import type { ComponentProps, ReactNode } from "react";
import { SubmitButton } from "../../ui/button";
import { FailureAlert } from "../../ui/failure-alert";
import { TextField } from "../../ui/text-field";
import { useSubmit } from "../../ui/use-submit";
import styles from "../auth.module.css";
import { useRecoveryCodeRequest } from "../use-recovery-code-request";
import { register, SIGNUP_FIELD_ERRORS, type SignupProblem } from "./register";

const FIELDS: readonly ComponentProps<typeof TextField>[] = [
  {
    label: "이메일",
    name: "email",
    type: "email",
    autoComplete: "username",
    placeholder: "name@example.com",
    hint: "로그인할 때 아이디로 씁니다.",
  },
  {
    label: "비밀번호",
    name: "password",
    type: "password",
    autoComplete: "new-password",
    hint: "8자 이상",
  },
  {
    label: "비밀번호 확인",
    name: "confirm",
    type: "password",
    autoComplete: "new-password",
  },
];

/** 회원가입 입력창과 버튼. 스크립트가 켜지기 전에 보내도 비밀번호가 주소에 붙지 않게 post 로 둔다. */
export function SignupForm(): ReactNode {
  const send = useRecoveryCodeRequest(register, SIGNUP_FIELD_ERRORS);
  const { busy, problem, onSubmit } = useSubmit(send);
  return (
    <form method="post" noValidate className={styles.form} onSubmit={onSubmit}>
      {FIELDS.map((field) => (
        <TextField
          key={field.name}
          {...field}
          error={SIGNUP_FIELD_ERRORS.messageFor(field.name, problem)}
        />
      ))}
      <SubmitButton busy={busy} busyLabel="가입하는 중">
        가입하기
      </SubmitButton>
      <SignupFailure problem={problem} />
    </form>
  );
}

/** 입력창을 고쳐서 풀리지 않는 문제의 알림. */
function SignupFailure({ problem }: { readonly problem: SignupProblem | null }): ReactNode {
  if (problem === null || SIGNUP_FIELD_ERRORS.includes(problem)) return null;
  const retry = "가입하기를 다시 눌러 주세요.";
  return <FailureAlert failure={problem} title="가입하지 못했어요" retry={retry} />;
}
