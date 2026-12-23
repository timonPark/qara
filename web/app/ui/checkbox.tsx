import { type ReactNode, useId } from "react";
import styles from "./checkbox.module.css";

type CheckboxProps = {
  readonly name: string;
  readonly label: string;
  /** 무엇을 하면 되는지. 있으면 오류 상태가 된다. */
  readonly error?: string;
  readonly onChange: () => void;
};

/** 확인란. 글자까지 눌리는 영역이다. */
export function Checkbox({ label, error, ...input }: CheckboxProps): ReactNode {
  const errorId = useId();
  const described = error ? { "aria-invalid": true, "aria-describedby": errorId } : {};
  return (
    <div>
      <label className={styles.label}>
        <input {...input} {...described} type="checkbox" className={styles.input} />
        {label}
      </label>
      {error && (
        <p id={errorId} className={styles.error}>
          {error}
        </p>
      )}
    </div>
  );
}
