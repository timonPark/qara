"use client";

import type { ReactNode } from "react";
import type { Failure } from "../../failure";
import { FailureAlert } from "../../ui/failure-alert";
import { AgreementList } from "../agreements/agreement-list";
import type { SlotProps } from "../stage-slots";
import { ApplyingFeedback, RETRY_FEEDBACK } from "./applying-feedback";
import { MakeFirst } from "./make-first";
import { usePrototype } from "./prototype-frame";
import { RemakePrototype } from "./remake-prototype";
import { prototypeTroubleWords } from "./prototype-trouble-words";
import { VersionList } from "./version-list";
import styles from "./versions.module.css";

/** 버전 목록의 제목. */
const TITLE = "만들어진 프로토타입";

/** 피드백을 반영하지 못했을 때의 글. */
const TROUBLE_WORDS = prototypeTroubleWords(
  RETRY_FEEDBACK,
  `문제정의 단계에 합의를 하나 이상 남긴 뒤, 여기서 ${RETRY_FEEDBACK}`,
);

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
  const prototype = usePrototype();
  const { reading } = prototype;
  if (reading.kind === "reading") return <p className={styles.note}>불러오는 중입니다.</p>;
  if (reading.kind === "failed") return <UnreadAlert failure={reading.failure} />;
  const { versions, hasDefinition } = reading;
  if (versions.length === 0) return <MakeFirst hasDefinition={hasDefinition} />;
  return (
    <>
      <ApplyingFeedback
        work={prototype}
        doing="피드백을 반영해 새 버전을 만드는 중입니다."
        words={TROUBLE_WORDS}
      />
      <VersionList instance={instance} title={TITLE} versions={versions} />
      <RemakePrototype hasDefinition={hasDefinition} />
    </>
  );
}

/** 버전을 불러오지 못한 이유와 할 일. */
function UnreadAlert({ failure }: { readonly failure: Failure }): ReactNode {
  const title = "프로토타입을 불러오지 못했어요";
  return <FailureAlert failure={failure} title={title} retry="화면을 새로 고쳐 주세요." />;
}
