import { type ReactNode, useId } from "react";
import styles from "./choice-cards.module.css";

/** 카드 하나. */
type Choice<Value extends string> = {
  readonly value: Value;
  readonly name: string;
  readonly note?: string;
};

type ChoiceCardsProps<Value extends string> = {
  /** 무엇을 고르는지. 화면에는 `legend` 자리에 보인다. */
  readonly legend: ReactNode;
  readonly choices: readonly Choice<Value>[];
  readonly chosen: Value;
  readonly onChoose: (value: Value) => void;
};

/** 여럿 가운데 하나를 고르는 카드들. */
export function ChoiceCards<Value extends string>(props: ChoiceCardsProps<Value>): ReactNode {
  const { legend, choices, chosen, onChoose } = props;
  const group = useId();
  return (
    <fieldset className={styles.choices}>
      <legend className={styles.legend}>{legend}</legend>
      {choices.map(({ value, ...text }) => (
        <ChoiceCard
          key={value}
          {...text}
          group={group}
          checked={value === chosen}
          onChoose={() => onChoose(value)}
        />
      ))}
    </fieldset>
  );
}

type ChoiceCardProps = {
  readonly name: string;
  readonly note?: string;
  /** 하나만 골라지는 묶음의 이름. */
  readonly group: string;
  readonly checked: boolean;
  readonly onChoose: () => void;
};

/** 카드 하나. 고른 것은 바탕과 체크로 함께 알린다. */
function ChoiceCard({ name, note, group, checked, onChoose }: ChoiceCardProps): ReactNode {
  return (
    <label className={styles.card}>
      <input
        type="radio"
        className={styles.radio}
        name={group}
        checked={checked}
        onChange={onChoose}
      />
      <span className={styles.name}>{name}</span>
      {note && <span className={styles.note}>{note}</span>}
    </label>
  );
}
