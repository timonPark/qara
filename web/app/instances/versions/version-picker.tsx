import type { ReactNode } from "react";
import { ChoiceCards } from "../../ui/choice-cards";
import type { ListedVersion } from "./versions-api";
import styles from "./versions.module.css";

type VersionPickerProps = {
  /** 번호 순서다. */
  readonly versions: readonly ListedVersion[];
  /** 지금 보는 버전의 번호. */
  readonly number: number;
  readonly onPick: (number: number) => void;
};

/** 지금 보는 버전을 바꾸는 카드들. 고를 것이 하나뿐이면 보이지 않는다. */
export function VersionPicker({ versions, number, onPick }: VersionPickerProps): ReactNode {
  if (versions.length < 2) return null;
  const choices = versions.map((one) => ({ value: `${one.number}`, name: `버전 ${one.number}` }));
  return (
    <div className={styles.picker}>
      <ChoiceCards
        inRow
        legend="보는 버전"
        choices={choices}
        chosen={`${number}`}
        onChoose={(value) => onPick(Number(value))}
      />
    </div>
  );
}
