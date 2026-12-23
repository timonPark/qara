import type { ReactNode } from "react";
import { SubmitButton } from "../../ui/button";
import { Checkbox } from "../../ui/checkbox";
import { FailureAlert } from "../../ui/failure-alert";
import { useSubmit } from "../../ui/use-submit";
import styles from "../auth.module.css";
import { FocusedTitle } from "../focused-title";
import type { CodeReason, PendingLogin } from "../pending-login";
import { CopyableCode } from "./copyable-code";
import { KEPT, type StartProblem, startWith } from "./start-with";

type CodeNotes = {
  /** 이 코드가 무엇인지. */
  readonly intro: string;
  /** 표시하지 않고 벗어나면 어떻게 들어갈 수 있는지. */
  readonly leaving: string;
};

const NOTES: Readonly<Record<CodeReason, CodeNotes>> = {
  "signed-up": {
    intro: "비밀번호를 잊었을 때 이 코드로 다시 정할 수 있습니다.",
    leaving: "계정은 이미 만들어져 있어 이메일과 비밀번호로 로그인할 수 있습니다.",
  },
  "password-changed": {
    intro: "비밀번호를 바꿨습니다. 쓰신 코드는 더는 쓸 수 없고, 새 코드가 나왔습니다.",
    leaving: "비밀번호는 이미 바뀌어 있어 새 비밀번호로 로그인할 수 있습니다.",
  },
};

/** 코드를 보여 주고, 보관했다고 표시하면 넘어가게 한다. */
export function RecoveryCodeForm({ pending }: { readonly pending: PendingLogin }): ReactNode {
  const notes = NOTES[pending.reason];
  const { busy, problem, clearProblem, onSubmit } = useSubmit(startWith(pending));
  return (
    <form method="post" noValidate className={styles.form} onSubmit={onSubmit}>
      <FocusedTitle>복구 코드</FocusedTitle>
      <p>
        {notes.intro} <strong>지금 한 번만 보여 드립니다.</strong>
      </p>
      <CopyableCode code={pending.recoveryCode} />
      <p className={styles.note}>이 화면을 벗어나면 코드를 다시 볼 수 없습니다. {notes.leaving}</p>
      <KeptCheckbox problem={problem} onChange={clearProblem} />
      <SubmitButton busy={busy} busyLabel="들어가는 중">
        시작하기
      </SubmitButton>
      <StartFailure problem={problem} />
    </form>
  );
}

/** 로그인하지 못했을 때의 알림. 새로 고치면 코드를 잃으므로 버튼을 다시 누르게 한다. */
function StartFailure({ problem }: { readonly problem: StartProblem | null }): ReactNode {
  if (problem === null || problem === "not-kept") return null;
  const retry = "시작하기를 다시 눌러 주세요.";
  return <FailureAlert failure={problem} title="시작하지 못했어요" retry={retry} />;
}

type KeptCheckboxProps = {
  readonly problem: StartProblem | null;
  readonly onChange: () => void;
};

/** 코드를 보관했다고 표시하는 확인란. */
function KeptCheckbox({ problem, onChange }: KeptCheckboxProps): ReactNode {
  const error = problem === "not-kept" ? "코드를 보관한 뒤 확인란을 눌러 주세요." : undefined;
  const label = "안전한 곳에 따로 보관했습니다";
  return <Checkbox name={KEPT} label={label} error={error} onChange={onChange} />;
}
