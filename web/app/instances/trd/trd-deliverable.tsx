"use client";

import type { ReactNode } from "react";
import { Alert } from "../../ui/alert";
import { FailureAlert } from "../../ui/failure-alert";
import { todoBefore } from "../confirm/confirm-stage";
import type { SlotProps } from "../stage-slots";
import { OptionCards } from "./option-cards";
import { QuestionForm } from "./question-form";
import styles from "./trd.module.css";
import type { Analysis } from "./trd-api";
import { type AnalysisWork, useAnalysis } from "./use-analysis";

/** TRD 단계의 결과물. */
export function TrdDeliverable({ instance }: SlotProps): ReactNode {
  const work = useAnalysis(instance.id);
  const { reading } = work;
  if (reading.kind === "reading") return <p className={styles.note}>불러오는 중입니다.</p>;
  if (reading.kind === "failed") {
    const title = "TRD 를 불러오지 못했어요";
    return <FailureAlert failure={reading.failure} title={title} retry="화면을 새로 고쳐 주세요." />;
  }
  const why = reading.can_analyze ? null : todoBefore(instance.stages, "trd");
  return <ReadAnalysis work={work} analysis={reading.analysis} why={why} />;
}

type ReadAnalysisProps = {
  readonly work: AnalysisWork;
  /** 분석한 적이 없으면 없다. */
  readonly analysis: Analysis | null;
  /** 지금 분석할 수 없는 까닭. 할 수 있으면 없다. */
  readonly why: string | null;
};

/** 분석하기 전이거나 PRD 가 바뀌었으면 질문을, 분석했으면 추천 카드를 보인다. */
function ReadAnalysis({ work, analysis, why }: ReadAnalysisProps): ReactNode {
  const { revision, ongoing, trouble } = work;
  const isOld = analysis?.prd_changed === true;
  const asks = analysis === null || isOld || ongoing !== null || trouble !== null;
  return (
    <>
      {isOld && <Alert title="PRD가 바뀌었어요"><p>아래 질문의 답을 살펴보고 다시 분석해 주세요.</p></Alert>}
      {asks && <QuestionForm work={work} answers={analysis?.answers ?? null} why={why} />}
      {/* 새로 분석하면 새로 그려, 앞서 고른 카드가 새 안에 남지 않게 한다. */}
      {analysis && <OptionCards key={revision} analysis={analysis} isMadeHere={revision > 0} />}
    </>
  );
}
