import { type ReactNode, useId } from "react";
import type { FieldName } from "../form-fields";
import styles from "./text-field.module.css";

type TextFieldProps = {
  readonly label: string;
  readonly name: FieldName;
  readonly type: "email" | "password";
  readonly autoComplete: string;
  readonly placeholder?: string;
  readonly hint?: string;
  /** 무엇을 고치면 되는지. 있으면 입력창이 오류 상태가 된다. */
  readonly error?: string;
};

/** 이름은 위, 설명과 오류는 아래에 있는 한 줄 입력창. */
export function TextField({ label, hint, error, ...input }: TextFieldProps): ReactNode {
  const id = useId();
  const noteId = `${id}-note`;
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
    </div>
  );
}
