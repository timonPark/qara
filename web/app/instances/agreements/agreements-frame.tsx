"use client";

import { createContext, type ReactNode, useContext } from "react";
import type { FrameProps } from "../stage-slots";
import { type StageAgreements, useAgreements } from "./use-agreements";

const AgreementsContext = createContext<StageAgreements | null>(null);

/**
 * 합의가 생기는 단계의 두 자리를 감싼다. 대화의 이름표와 결과물 자리의 목록이 같은 합의를 보게 해,
 * 한쪽에서 바꾸면 다른 쪽에도 바로 보인다.
 */
export function AgreementsFrame({ instance, stage, children }: FrameProps): ReactNode {
  const agreements = useAgreements({ instanceId: instance.id, stage });
  return <AgreementsContext value={agreements}>{children}</AgreementsContext>;
}

/** 연 단계의 합의. 합의가 생기지 않는 단계에는 없다. */
export function useStageAgreements(): StageAgreements | null {
  return useContext(AgreementsContext);
}
