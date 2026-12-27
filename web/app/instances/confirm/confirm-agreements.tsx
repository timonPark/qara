"use client";

import type { ReactNode } from "react";
import { useStageAgreements } from "../agreements/agreements-frame";
import type { SlotProps } from "../stage-slots";
import { ConfirmStage } from "./confirm-stage";

/** 합의가 하나 이상 있어야 하는 단계의 확정. 합의를 다 읽기 전에는 할 일을 알 수 없어 비워 둔다. */
export function ConfirmAgreements(props: SlotProps): ReactNode {
  const agreements = useStageAgreements();
  if (agreements?.reading.kind !== "read") return null;
  const hasAgreement = agreements.all.some(({ state }) => state === "agreed");
  const todo = hasAgreement ? null : "합의를 하나 이상 남기면 확정할 수 있습니다.";
  return <ConfirmStage {...props} todo={todo} />;
}
