import type { ReactNode } from "react";
import { SubmitButton } from "../../ui/button";
import { FailureAlert } from "../../ui/failure-alert";
import { TextField } from "../../ui/text-field";
import { useSubmit } from "../../ui/use-submit";
import styles from "../auth.module.css";
import { CODE_FIELD_ERRORS, type CodeProblem, checkThen, type OnChecked } from "./check-code";
import { ResendCode } from "./resend-code";

type CodeStepProps = {
  readonly email: string;
  /** 맞았던 코드를 그사이 못 쓰게 되어 돌아왔는가. */
  readonly refused: boolean;
  readonly onChecked: OnChecked;
};

/** 메일로 받은 코드를 넣는다. */
export function CodeStep({ email, refused, onChecked }: CodeStepProps): ReactNode {
  const send = checkThen(email, onChecked);
  const { busy, problem, onSubmit } = useSubmit(send, refused ? "invalid-code" : null);
  return (
    <>
      <form method="post" noValidate className={styles.form} onSubmit={onSubmit}>
        <p className={styles.note}>
          {email} 로 가입했다면 숫자 6자리 코드가 메일로 갑니다. 10분 안에 넣어 주세요.
        </p>
        <CodeField problem={problem} />
        <SubmitButton busy={busy} busyLabel="확인하는 중">
          확인
        </SubmitButton>
        <CheckFailure problem={problem} />
      </form>
      <ResendCode email={email} />
    </>
  );
}

/** 코드 입력창. 나타나면 바로 넣을 수 있게 초점을 받는다. */
function CodeField({ problem }: { readonly problem: CodeProblem | null }): ReactNode {
  return (
    <TextField
      label="코드"
      name="code"
      type="text"
      inputMode="numeric"
      autoComplete="one-time-code"
      spellCheck={false}
      autoFocus
      hint="메일이 보이지 않으면 스팸함도 확인해 주세요."
      error={CODE_FIELD_ERRORS.messageFor("code", problem)}
    />
  );
}

/** 입력창을 고쳐서 풀리지 않는 문제의 알림. */
function CheckFailure({ problem }: { readonly problem: CodeProblem | null }): ReactNode {
  if (problem === null || CODE_FIELD_ERRORS.includes(problem)) return null;
  const retry = "확인을 다시 눌러 주세요.";
  return <FailureAlert failure={problem} title="코드를 확인하지 못했어요" retry={retry} />;
}
