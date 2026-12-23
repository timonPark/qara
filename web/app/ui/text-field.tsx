import { type ComponentProps, useId } from "react";
import styles from "./text-field.module.css";

type Props = Omit<ComponentProps<"input">, "id" | "className"> & {
  label: string;
  hint?: string;
  /** 무엇을 고치면 되는지. 있으면 입력창이 오류 상태가 된다. */
  error?: string;
};

/** 이름은 위, 설명과 오류는 아래에 있는 한 줄 입력창. */
export function TextField({ label, hint, error, ...input }: Props) {
  const id = useId();
  const hintId = hint && `${id}-hint`;
  const errorId = error && `${id}-error`;
  return (
    <div className={styles.field}>
      <label htmlFor={id}>{label}</label>
      <input
        {...input}
        id={id}
        className={styles.input}
        aria-invalid={error ? true : undefined}
        aria-describedby={[errorId, hintId].filter(Boolean).join(" ") || undefined}
      />
      {hint && (
        <p id={hintId} className={styles.hint}>
          {hint}
        </p>
      )}
      {error && (
        <p id={errorId} className={styles.error}>
          {error}
        </p>
      )}
    </div>
  );
}
