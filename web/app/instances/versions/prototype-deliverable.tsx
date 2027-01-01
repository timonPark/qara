"use client";

import { type ReactNode, type RefObject, useEffect, useRef, useState } from "react";
import type { Failure } from "../../failure";
import { Button } from "../../ui/button";
import { FailureAlert } from "../../ui/failure-alert";
import { AgreementList } from "../agreements/agreement-list";
import type { SlotProps } from "../stage-slots";
import { MakeFirst } from "./make-first";
import { usePrototype } from "./prototype-frame";
import { PrototypeViewer } from "./prototype-viewer";
import type { ListedVersion } from "./versions-api";
import styles from "./versions.module.css";

/** 버전 목록의 제목. */
const TITLE = "만들어진 프로토타입";

/** 프로토타입 단계의 결과물. 만든 버전과 합의 목록이다. */
export function PrototypeDeliverable({ instance }: SlotProps): ReactNode {
  return (
    <>
      <div className={styles.group}>
        <h3 className={styles.title}>{TITLE}</h3>
        <Versions instance={instance} />
      </div>
      <AgreementList />
    </>
  );
}

/** 읽어 온 버전들. 하나도 없으면 만드는 버튼. */
function Versions({ instance }: Pick<SlotProps, "instance">): ReactNode {
  const { reading } = usePrototype();
  if (reading.kind === "reading") return <p className={styles.note}>불러오는 중입니다.</p>;
  if (reading.kind === "failed") return <UnreadAlert failure={reading.failure} />;
  const { versions, hasDefinition } = reading;
  if (versions.length === 0) return <MakeFirst hasDefinition={hasDefinition} />;
  return <VersionList instance={instance} versions={versions} />;
}

type VersionListProps = Pick<SlotProps, "instance"> & { readonly versions: readonly ListedVersion[] };

/** 버전들과, 고른 버전을 띄우는 보기 창. */
function VersionList({ instance, versions }: VersionListProps): ReactNode {
  const [viewing, setViewing] = useState<number | null>(null);
  return (
    <>
      <ul aria-label={TITLE} className={styles.list}>
        {versions.map((version) => (
          <VersionItem key={version.number} version={version} view={setViewing} />
        ))}
      </ul>
      {viewing !== null && (
        <PrototypeViewer instance={instance} number={viewing} onClose={() => setViewing(null)} />
      )}
    </>
  );
}

type VersionItemProps = {
  readonly version: ListedVersion;
  /** 이 번호의 버전을 띄운다. */
  readonly view: (number: number) => void;
};

/** 버전 하나. 번호와, 무엇으로 만들었는지가 보인다. */
function VersionItem({ version: { number, feedback }, view }: VersionItemProps): ReactNode {
  const openButton = useFocusWhenMade();
  return (
    <li className={styles.version}>
      <p className={styles.number}>버전 {number}</p>
      <p className={styles.note}>{feedback ?? "문제정의에서 합의한 것으로 만듦"}</p>
      <div className={styles.buttons}>
        <Button ref={openButton} onClick={() => view(number)}>
          버전 {number} 열어 보기
        </Button>
      </div>
    </li>
  );
}

/**
 * 이 화면에서 만든 버전을 여는 버튼에 붙인다. 만드는 버튼이 사라지며 초점을 잃었으면 여기에 준다.
 * 그사이 다른 곳을 쓰고 있으면 초점을 빼앗지 않는다.
 */
function useFocusWhenMade(): RefObject<HTMLButtonElement | null> {
  const button = useRef<HTMLButtonElement>(null);
  const isMadeHere = usePrototype().revision > 0;
  useEffect(() => {
    if (isMadeHere && document.activeElement === document.body) button.current?.focus();
  }, [isMadeHere]);
  return button;
}

/** 버전을 불러오지 못한 이유와 할 일. */
function UnreadAlert({ failure }: { readonly failure: Failure }): ReactNode {
  const title = "프로토타입을 불러오지 못했어요";
  return <FailureAlert failure={failure} title={title} retry="화면을 새로 고쳐 주세요." />;
}
