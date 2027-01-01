"use client";

import type { ReactNode } from "react";
import type { SlotProps } from "../stage-slots";
import { ApplyingFeedback, RETRY_FEEDBACK } from "./applying-feedback";
import { PrdDocument, PrdOpening, UnreadPrd } from "./prd-document";
import { usePrd } from "./prd-frame";
import { prdTroubleWords } from "./prd-trouble-words";
import { RewritePrd } from "./rewrite-prd";
import { WritePrd } from "./write-prd";

/** 피드백을 반영하지 못했을 때의 글. */
const TROUBLE_WORDS = prdTroubleWords(
  RETRY_FEEDBACK,
  `앞 단계를 먼저 모두 확정한 뒤, 여기서 ${RETRY_FEEDBACK}`,
);

/** PRD 단계의 결과물. 아직 쓰지 않았으면 쓰는 버튼이다. */
export function PrdDeliverable(props: SlotProps): ReactNode {
  const prd = usePrd();
  const { reading } = prd;
  if (reading.kind === "reading") return <PrdOpening />;
  if (reading.kind === "failed") return <UnreadPrd failure={reading.failure} />;
  if (reading.latest === null) return <WritePrd {...props} />;
  const state = props.instance.stages.find(({ kind }) => kind === props.stage)?.state ?? "waiting";
  const doing = "피드백을 반영해 PRD 전체를 다시 쓰는 중입니다.";
  return (
    <>
      <ApplyingFeedback work={prd} doing={doing} words={TROUBLE_WORDS} />
      {state === "recheck" && <RewritePrd {...props} />}
      <PrdDocument versions={reading.versions} state={state} />
    </>
  );
}
