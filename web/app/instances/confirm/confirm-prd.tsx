"use client";

import type { ReactNode } from "react";
import type { SlotProps } from "../stage-slots";
import { usePrd } from "../versions/prd-frame";
import { ConfirmStage } from "./confirm-stage";

/** 버전이 하나 이상 있어야 하는 PRD 단계의 확정. 확정한 뒤에도 PRD 단계에 머문다. 버전을 다 읽기 전에는 비워 둔다. */
export function ConfirmPrd(props: SlotProps): ReactNode {
  const { reading } = usePrd();
  if (reading.kind !== "read") return null;
  const todo = reading.latest === null ? "PRD 를 쓰면 확정할 수 있습니다." : null;
  return <ConfirmStage {...props} todo={todo} movesOn={false} />;
}
