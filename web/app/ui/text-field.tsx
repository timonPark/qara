import { type ReactNode, useId } from "react";
import type { FieldName } from "../form-fields";
import styles from "./text-field.module.css";

type TextFieldProps = {
  readonly label: string;
  readonly name: FieldName;
  readonly type: "email" | "password" | "text";
  readonly autoComplete: string;
  /** 비밀인 글자를 받으면 끈다. 켜 두면 브라우저가 밖의 맞춤법 검사 서버로 보낼 수 있다. */
  readonly spellCheck?: false;
  /** 휴대폰에서 띄울 자판. */
  readonly inputMode?: "numeric";
  /** 화면이 바뀌며 나타날 때 초점을 받는다. */
  readonly autoFocus?: true;
  readonly placeholder?: string;
  /** 처음에 들어 있을 값. */
  readonly defaultValue?: string;
  readonly hint?: string;
  /** 설명 아래에 놓을 것. 예: 저장한 값을 지우는 버튼 */
  readonly action?: ReactNode;
  /** 무엇을 고치면 되는지. 있으면 입력창이 오류 상태가 된다. */
  readonly error?: string;
};

/** 이름은 위, 설명과 오류는 아래에 있는 한 줄 입력창. */
export function TextField({ label, hint, action, error, ...input }: TextFieldProps): ReactNode {
  const [id, noteId] = [useId(), useId()];
  return (
    <div className={styles.field}>
      <label htmlFor={id}>{label}</label>
      <input
        {...input}
        id={id}
        className={styles.input}
        aria-invalid={error !== undefined}
        aria-describedby={noteId}
      />
      <div id={noteId}>
        {hint && <p className={styles.hint}>{hint}</p>}
        {error && <p className={styles.error}>{error}</p>}
      </div>
      <div className={styles.action}>{action}</div>
    </div>
  );
}
