"use client";

import { type ReactNode, useState } from "react";
import type { Failure } from "../../failure";
import { FailureAlert } from "../../ui/failure-alert";
import { AgreedItem, DiscardedItem, type Moved } from "./agreement-items";
import type { Agreement } from "./agreements-api";
import { useStageAgreements } from "./agreements-frame";
import styles from "./agreements.module.css";
import type { StageAgreements } from "./use-agreements";

/** 연 단계의 합의와 버린 합의. 합의가 생기는 단계의 결과물 자리에 끼운다. */
export function AgreementList(): ReactNode {
  const agreements = useStageAgreements();
  if (agreements === null) return null;
  const { reading } = agreements;
  if (reading.kind === "failed") return <UnreadAlert failure={reading.failure} />;
  if (reading.kind === "reading") {
    return <p className={styles.nothing}>합의를 불러오는 중입니다.</p>;
  }
  return <ReadAgreements agreements={agreements} />;
}

/** 합의를 불러오지 못한 이유와 할 일. */
function UnreadAlert({ failure }: { readonly failure: Failure }): ReactNode {
  const title = "합의를 불러오지 못했어요";
  return <FailureAlert failure={failure} title={title} retry="화면을 새로 고쳐 주세요." />;
}

/** 읽어 온 합의들. */
function ReadAgreements({ agreements }: { readonly agreements: StageAgreements }): ReactNode {
  const [moved, setMoved] = useState<Moved | null>(null);
  const inState = (state: Agreement["state"]): readonly Agreement[] =>
    agreements.all.filter((agreement) => agreement.state === state);
  const [agreed, discarded] = [inState("agreed"), inState("discarded")];
  const shared = { agreements, moved, setMoved };
  return (
    <>
      <Group title="합의한 것" empty={<NothingAgreed />}>
        {agreed.map((one) => <AgreedItem key={one.id} agreement={one} {...shared} />)}
      </Group>
      {discarded.length > 0 && (
        <Group title="버린 합의">
          {discarded.map((one) => <DiscardedItem key={one.id} agreement={one} {...shared} />)}
        </Group>
      )}
    </>
  );
}

type GroupProps = {
  readonly title: string;
  readonly children: readonly ReactNode[];
  /** 하나도 없을 때 보일 것. */
  readonly empty?: ReactNode;
};

/** 제목이 붙은 합의 묶음 하나. */
function Group({ title, children, empty }: GroupProps): ReactNode {
  return (
    <div className={styles.group}>
      <h3 className={styles.title}>{title}</h3>
      {children.length === 0 ? empty : <ul aria-label={title} className={styles.list}>{children}</ul>}
    </div>
  );
}

/** 합의가 없을 때 무엇을 하면 되는지. */
function NothingAgreed(): ReactNode {
  return (
    <p className={styles.nothing}>
      아직 합의한 것이 없습니다. 대화에서 AI 의 제안(○)을 누르면 합의로 남습니다.
    </p>
  );
}
