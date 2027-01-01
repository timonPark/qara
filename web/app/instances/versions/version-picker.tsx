import type { ReactNode } from "react";
import { ChoiceCards } from "../../ui/choice-cards";
import type { ListedVersion } from "./versions-api";
import styles from "./versions.module.css";

type VersionPickerProps = {
  /** 보일 순서다. */
  readonly versions: readonly ListedVersion[];
  /** 지금 보는 버전의 번호. */
  readonly number: number;
  /** 주면 카드마다 번호 아래에 이 글을 함께 보인다. 없으면 번호만 한 줄에 둔다. */
  readonly noteOf?: (version: ListedVersion) => string;
  readonly onPick: (number: number) => void;
};

/** 지금 보는 버전을 바꾸는 카드들. 고를 것이 하나뿐이면 보이지 않는다. */
export function VersionPicker({ versions, number, noteOf, onPick }: VersionPickerProps): ReactNode {
  if (versions.length < 2) return null;
  const choices = versions.map((one) => ({
    value: `${one.number}`,
    name: `버전 ${one.number}`,
    note: noteOf?.(one),
  }));
  return (
    <div className={noteOf ? styles.notedPicker : styles.picker}>
      <ChoiceCards
        inRow={noteOf === undefined}
        legend="보는 버전"
        choices={choices}
        chosen={`${number}`}
        onChoose={(value) => onPick(Number(value))}
      />
    </div>
  );
}
