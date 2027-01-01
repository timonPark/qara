import { type ReactNode, type RefObject, useEffect, useRef, useState } from "react";
import { Button } from "../../ui/button";
import type { SlotProps } from "../stage-slots";
import { usePrototype } from "./prototype-frame";
import { PrototypeViewer } from "./prototype-viewer";
import { type ListedVersion, madeFrom, PROTOTYPE_ORIGINS } from "./versions-api";
import styles from "./versions.module.css";

type VersionListProps = Pick<SlotProps, "instance"> & {
  /** 목록의 이름. */
  readonly title: string;
  /** 번호 순서다. */
  readonly versions: readonly ListedVersion[];
};

/** 최신 것부터 보이는 버전들과, 고른 버전을 띄우는 보기 창. */
export function VersionList({ instance, title, versions }: VersionListProps): ReactNode {
  const [viewing, setViewing] = useState<number | null>(null);
  const viewed = versions.find(({ number }) => number === viewing);
  const latest = versions.at(-1);
  return (
    <>
      <ul aria-label={title} className={styles.list}>
        {versions.toReversed().map((version) => (
          <VersionItem key={version.number} {...{ version, isLatest: version === latest }} view={setViewing} />
        ))}
      </ul>
      {viewed && (
        <PrototypeViewer {...{ instance, versions }} version={viewed} onPick={setViewing} onClose={() => setViewing(null)} />
      )}
    </>
  );
}

type VersionItemProps = {
  readonly version: ListedVersion;
  readonly isLatest: boolean;
  /** 이 번호의 버전을 띄운다. */
  readonly view: (number: number) => void;
};

/** 버전 하나. 번호와, 무엇으로 만들었는지가 보인다. */
function VersionItem({ version, isLatest, view }: VersionItemProps): ReactNode {
  const openButton = useFocusWhenMade(isLatest);
  const { number } = version;
  return (
    <li className={styles.version}>
      <p className={styles.number}>버전 {number}</p>
      <p className={styles.origin}>{madeFrom(version, PROTOTYPE_ORIGINS)}</p>
      <div className={styles.buttons}>
        <Button ref={openButton} onClick={() => view(number)}>
          버전 {number} 열어 보기
        </Button>
      </div>
    </li>
  );
}

/**
 * 이 화면에서 방금 만든 버전을 여는 버튼에 붙인다. 만드는 버튼이 사라지며 초점을 잃었으면 여기에 준다.
 * 그사이 다른 곳을 쓰고 있으면 초점을 빼앗지 않는다.
 */
function useFocusWhenMade(isLatest: boolean): RefObject<HTMLButtonElement | null> {
  const button = useRef<HTMLButtonElement>(null);
  const isMadeHere = usePrototype().revision > 0 && isLatest;
  useEffect(() => {
    if (isMadeHere && document.activeElement === document.body) button.current?.focus();
  }, [isMadeHere]);
  return button;
}
