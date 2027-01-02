import { type ReactNode, useId } from "react";
import type { FieldName } from "../form-fields";
import styles from "./text-field.module.css";

/** 보기 하나. 답하지 않은 것을 뜻하는 보기의 값은 빈 글이다. */
export type SelectChoice = { readonly value: string; readonly name: string };

type SelectFieldProps = {
  readonly label: string;
  readonly name: FieldName;
  readonly choices: readonly SelectChoice[];
  /** 처음에 골라져 있을 값. */
  readonly defaultValue: string;
};

/** 이름은 위에 있고, 보기 가운데 하나를 고르는 칸. 모양은 입력창과 같다. */
export function SelectField({ label, choices, ...select }: SelectFieldProps): ReactNode {
  const id = useId();
  return (
    <div className={styles.field}>
      <label htmlFor={id}>{label}</label>
      <select {...select} id={id} className={styles.input}>
        {choices.map(({ value, name }) => (
          <option key={value} value={value}>
            {name}
          </option>
        ))}
      </select>
    </div>
  );
}
