"use client";

import type { ReactNode } from "react";
import { FailureAlert } from "../../ui/failure-alert";
import type { SlotProps } from "../stage-slots";
import { usePrd } from "./prd-frame";
import { ResultDocument } from "./result-document";
import styles from "./versions.module.css";
import { WritePrd } from "./write-prd";

/** PRD 단계의 결과물. 아직 쓰지 않았으면 쓰는 버튼이다. */
export function PrdDeliverable(props: SlotProps): ReactNode {
  const { reading, revision } = usePrd();
  if (reading.kind === "reading") return <p className={styles.note}>불러오는 중입니다.</p>;
  if (reading.kind === "failed") {
    const title = "PRD 를 불러오지 못했어요";
    return <FailureAlert failure={reading.failure} title={title} retry="화면을 새로 고쳐 주세요." />;
  }
  if (reading.latest === null) return <WritePrd {...props} />;
  const state = props.instance.stages.find(({ kind }) => kind === props.stage)?.state ?? "waiting";
  return (
    <ResultDocument
      name="PRD"
      body={reading.latest.body}
      state={state}
      isMadeHere={revision > 0}
    />
  );
}
