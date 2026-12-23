"use client";

import type { ComponentProps, ReactNode } from "react";
import { Alert } from "../../ui/alert";
import { SubmitButton } from "../../ui/button";
import { FailureAlert } from "../../ui/failure-alert";
import { TextField } from "../../ui/text-field";
import { useSubmit } from "../../ui/use-submit";
import styles from "../auth.module.css";
import { useRecoveryCodeRequest } from "../use-recovery-code-request";
import { RESET_FIELD_ERRORS, type ResetProblem, reset } from "./reset";

const FIELDS: readonly ComponentProps<typeof TextField>[] = [
  {
    label: "이메일",
    name: "email",
    type: "email",
    autoComplete: "username",
    placeholder: "name@example.com",
  },
  {
    label: "복구 코드",
    name: "recovery-code",
    type: "text",
    autoComplete: "off",
    spellCheck: false,
  },
  {
    label: "새 비밀번호",
    name: "password",
    type: "password",
    autoComplete: "new-password",
    hint: "8자 이상",
  },
  {
    label: "새 비밀번호 확인",
    name: "confirm",
    type: "password",
    autoComplete: "new-password",
  },
];

/** 비밀번호 초기화 입력창과 버튼. 스크립트가 켜지기 전에 보내도 비밀번호가 주소에 붙지 않게 post 로 둔다. */
export function ResetPasswordForm(): ReactNode {
  const send = useRecoveryCodeRequest(reset, RESET_FIELD_ERRORS);
  const { busy, problem, onSubmit } = useSubmit(send);
  return (
    <form method="post" noValidate className={styles.form} onSubmit={onSubmit}>
      <p className={styles.note}>
        가입하거나 비밀번호를 바꿀 때 받은 복구 코드로 새 비밀번호를 정합니다.
      </p>
      <ResetFields problem={problem} />
      <SubmitButton busy={busy} busyLabel="비밀번호를 바꾸는 중">
        비밀번호 바꾸기
      </SubmitButton>
      <ResetFailure problem={problem} />
    </form>
  );
}

/** 입력창들과, 고칠 입력창 아래의 글. */
function ResetFields({ problem }: { readonly problem: ResetProblem | null }): ReactNode {
  return FIELDS.map((field) => (
    <TextField
      key={field.name}
      {...field}
      error={RESET_FIELD_ERRORS.messageFor(field.name, problem)}
    />
  ));
}

/** 바꾸지 못한 이유. 이메일과 복구 코드 가운데 어느 쪽이 틀렸는지는 말하지 않는다. */
function ResetFailure({ problem }: { readonly problem: ResetProblem | null }): ReactNode {
  const title = "비밀번호를 바꾸지 못했어요";
  if (problem === null || RESET_FIELD_ERRORS.includes(problem)) return null;
  if (problem !== "invalid-credentials") {
    const retry = "비밀번호 바꾸기를 다시 눌러 주세요.";
    return <FailureAlert failure={problem} title={title} retry={retry} />;
  }
  return (
    <Alert title={title}>
      <p>이메일이나 복구 코드가 맞지 않습니다. 확인하고 다시 넣어 주세요.</p>
    </Alert>
  );
}
