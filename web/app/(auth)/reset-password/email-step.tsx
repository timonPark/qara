import type { ReactNode } from "react";
import { sendResetCode } from "../../auth-api";
import type { Failure } from "../../failure";
import { FieldErrors, readField } from "../../form-fields";
import { SubmitButton } from "../../ui/button";
import { FailureAlert } from "../../ui/failure-alert";
import { TextField } from "../../ui/text-field";
import { type Send, useSubmit } from "../../ui/use-submit";
import styles from "../auth.module.css";
import { EMAIL_ERROR } from "../email-error";

type OnSent = (email: string) => void;

const FIELD_ERRORS = new FieldErrors<"invalid-email">({ "invalid-email": EMAIL_ERROR });

/** 코드를 받을 이메일을 넣는다. */
export function EmailStep({ onSent }: { readonly onSent: OnSent }): ReactNode {
  const { busy, problem, onSubmit } = useSubmit(sendThen(onSent));
  return (
    <form method="post" noValidate className={styles.form} onSubmit={onSubmit}>
      <p className={styles.note}>가입한 이메일로 비밀번호를 다시 정할 코드를 보냅니다.</p>
      <TextField
        label="이메일"
        name="email"
        type="email"
        autoComplete="username"
        placeholder="name@example.com"
        error={FIELD_ERRORS.messageFor("email", problem)}
      />
      <SubmitButton busy={busy} busyLabel="코드를 보내는 중">
        코드 보내기
      </SubmitButton>
      <SendFailure problem={problem} />
    </form>
  );
}

/** 코드를 보내고 다음으로 넘어간다. */
function sendThen(onSent: OnSent): Send<Failure> {
  return async (form) => {
    const email = readField(form, "email").trim();
    const result = await sendResetCode(email);
    if (result.ok) {
      onSent(email);
      return null;
    }
    FIELD_ERRORS.focus(form, result.failure);
    return result.failure;
  };
}

/** 입력창을 고쳐서 풀리지 않는 문제의 알림. */
function SendFailure({ problem }: { readonly problem: Failure | null }): ReactNode {
  if (problem === null || FIELD_ERRORS.includes(problem)) return null;
  const retry = "코드 보내기를 다시 눌러 주세요.";
  return <FailureAlert failure={problem} title="코드를 보내지 못했어요" retry={retry} />;
}
