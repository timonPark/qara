import type { ReactNode } from "react";
import type { Failure } from "../../failure";
import type { StageState } from "../../stages";
import { FailureAlert } from "../../ui/failure-alert";
import { usePrd } from "./prd-frame";
import { ResultDocument } from "./result-document";
import { VersionPicker } from "./version-picker";
import { type ListedVersion, madeFrom } from "./versions-api";
import styles from "./versions.module.css";

/** 무엇으로 쓴 버전인가. */
function originOf(version: ListedVersion): string {
  return madeFrom(version, {
    first: "프로토타입까지 정한 내용으로 씀",
    again: "바뀐 앞 단계 내용으로 다시 씀",
  });
}

type PrdDocumentProps = {
  /** 번호 순서다. */
  readonly versions: readonly ListedVersion[];
  /** PRD 단계의 상태. */
  readonly state: StageState;
};

/** 지금 보는 버전의 PRD 전체와, 다른 버전을 고르는 카드들. 최신 것부터 보인다. */
export function PrdDocument({ versions, state }: PrdDocumentProps): ReactNode {
  const { number, view } = usePrd().viewed;
  const picker = { versions: versions.toReversed(), noteOf: originOf, onPick: view };
  return (
    <div className={styles.reading}>
      {/* 새 버전이 생기면 새로 그려, 넘겨 둔 카드 자리가 맨 위의 새 카드로 돌아오게 한다. */}
      {number !== null && <VersionPicker key={versions.length} {...picker} number={number} />}
      <ViewedDocument state={state} />
    </div>
  );
}

/** 지금 보는 버전의 내용. 이전 버전에는 단계의 상태를 보이지 않는다. 확정되는 것은 최신 버전이다. */
function ViewedDocument({ state }: Pick<PrdDocumentProps, "state">): ReactNode {
  const { revision, viewed } = usePrd();
  const { opening, isLatest, isPicked } = viewed;
  if (opening.kind === "reading") return <PrdOpening />;
  if (opening.kind === "failed") return <UnreadPrd failure={opening.failure} />;
  const shown = isLatest ? state : "older";
  const { number, body } = opening.version;
  const isMadeHere = revision > 0 && !isPicked;
  // 버전이 바뀌면 새로 그린다. 골라서 바뀐 문서가 초점을 가져가지 않고, 새로 만든 문서는 가져간다.
  return <ResultDocument key={number} name="PRD" {...{ body, isMadeHere }} state={shown} />;
}

/** PRD 를 읽는 중이라는 것. */
export function PrdOpening(): ReactNode {
  return <p className={styles.note}>불러오는 중입니다.</p>;
}

/** PRD 를 불러오지 못한 것과 할 일. */
export function UnreadPrd({ failure }: { readonly failure: Failure }): ReactNode {
  const title = "PRD 를 불러오지 못했어요";
  return <FailureAlert failure={failure} title={title} retry="화면을 새로 고쳐 주세요." />;
}
