"use client";

import type { ComponentProps, ReactNode } from "react";
import { Alert } from "../../ui/alert";
import { SubmitButton } from "../../ui/button";
import { FailureAlert } from "../../ui/failure-alert";
import { TextField } from "../../ui/text-field";
import { useSubmit } from "../../ui/use-submit";
import styles from "../auth.module.css";
import { LOGIN_FIELD_ERRORS, type LoginProblem, submitLogin } from "./submit-login";

const FIELDS: readonly ComponentProps<typeof TextField>[] = [
  {
    label: "이메일",
    name: "email",
    type: "email",
    autoComplete: "username",
    placeholder: "name@example.com",
  },
  { label: "비밀번호", name: "password", type: "password", autoComplete: "current-password" },
];

/** 로그인 입력창과 버튼. 스크립트가 켜지기 전에 보내도 비밀번호가 주소에 붙지 않게 post 로 둔다. */
export function LoginForm(): ReactNode {
  const { busy, problem, onSubmit } = useSubmit(submitLogin);
  return (
    <form method="post" noValidate className={styles.form} onSubmit={onSubmit}>
      {FIELDS.map((field) => (
        <TextField
          key={field.name}
          {...field}
          error={LOGIN_FIELD_ERRORS.messageFor(field.name, problem)}
        />
      ))}
      <SubmitButton busy={busy} busyLabel="로그인하는 중">
        로그인
      </SubmitButton>
      <LoginFailure problem={problem} />
    </form>
  );
}

/** 로그인하지 못한 이유. 이메일과 비밀번호 가운데 어느 쪽이 틀렸는지는 말하지 않는다. */
function LoginFailure({ problem }: { readonly problem: LoginProblem | null }): ReactNode {
  const title = "로그인하지 못했어요";
  if (problem === null || LOGIN_FIELD_ERRORS.includes(problem)) return null;
  if (problem !== "invalid-credentials") {
    return <FailureAlert failure={problem} title={title} retry="로그인을 다시 눌러 주세요." />;
  }
  return (
    <Alert title={title}>
      <p>이메일이나 비밀번호가 맞지 않습니다. 확인하고 다시 넣어 주세요.</p>
    </Alert>
  );
}
