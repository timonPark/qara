import type { ComponentProps, ReactNode } from "react";
import { type ReceivedCode, resetPassword } from "../../auth-api";
import type { Failure } from "../../failure";
import { FieldErrors, readField } from "../../form-fields";
import { openFresh } from "../../open-fresh";
import { HOME_PATH } from "../../paths";
import { SubmitButton } from "../../ui/button";
import { FailureAlert } from "../../ui/failure-alert";
import { TextField } from "../../ui/text-field";
import { type Send, useSubmit } from "../../ui/use-submit";
import styles from "../auth.module.css";
import { NEW_PASSWORD_ERRORS, type NewPasswordProblem } from "../new-password-errors";

type Problem = Failure | NewPasswordProblem;

type PasswordStepProps = {
  readonly received: ReceivedCode;
  /** 그사이 코드를 못 쓰게 됐을 때. */
  readonly onCodeRefused: () => void;
};

const FIELD_ERRORS = new FieldErrors<NewPasswordProblem>(NEW_PASSWORD_ERRORS);

const FIELDS: readonly ComponentProps<typeof TextField>[] = [
  {
    label: "새 비밀번호",
    name: "password",
    type: "password",
    autoComplete: "new-password",
    autoFocus: true,
    hint: "8자 이상",
  },
  {
    label: "새 비밀번호 확인",
    name: "confirm",
    type: "password",
    autoComplete: "new-password",
  },
];

/** 새 비밀번호를 정한다. 바뀌면 로그인된 첫 화면으로 간다. */
export function PasswordStep(props: PasswordStepProps): ReactNode {
  const { busy, problem, onSubmit } = useSubmit(changeWith(props));
  return (
    <form method="post" noValidate className={styles.form} onSubmit={onSubmit}>
      <p className={styles.note}>바꾸면 로그인해 있던 다른 브라우저는 모두 로그아웃됩니다.</p>
      {FIELDS.map((field) => (
        <TextField
          key={field.name}
          {...field}
          error={FIELD_ERRORS.messageFor(field.name, problem)}
        />
      ))}
      <SubmitButton busy={busy} busyLabel="비밀번호를 바꾸는 중">
        비밀번호 바꾸기
      </SubmitButton>
      <ChangeFailure problem={problem} />
    </form>
  );
}

/** 비밀번호를 바꾼다. 막혔으면 고칠 곳으로 보낸다. */
function changeWith({ received, onCodeRefused }: PasswordStepProps): Send<Problem> {
  return async (form) => {
    const problem = await change(form, received);
    if (problem === null) openFresh(HOME_PATH);
    else if (problem === "invalid-code") onCodeRefused();
    else FIELD_ERRORS.focus(form, problem);
    return problem;
  };
}

/** 두 비밀번호가 다르면 서버에 보내지 않는다. */
async function change(form: HTMLFormElement, received: ReceivedCode): Promise<Problem | null> {
  const newPassword = readField(form, "password");
  if (newPassword !== readField(form, "confirm")) return "passwords-differ";
  const result = await resetPassword(received, newPassword);
  return result.ok ? null : result.failure;
}

/** 입력창을 고쳐서 풀리지 않는 문제의 알림. */
function ChangeFailure({ problem }: { readonly problem: Problem | null }): ReactNode {
  if (problem === null || FIELD_ERRORS.includes(problem)) return null;
  const retry = "비밀번호 바꾸기를 다시 눌러 주세요.";
  return <FailureAlert failure={problem} title="비밀번호를 바꾸지 못했어요" retry={retry} />;
}
