"use client";

import type { ReactNode } from "react";
import { PrdDownloads } from "../downloads/prd-downloads";
import { stageIn } from "../instances";
import type { SlotProps } from "../stage-slots";
import { UnfoldingButton } from "../unfolding";
import { usePrd } from "../versions/prd-frame";
import { ConfirmStage } from "./confirm-stage";

/** 버전이 하나 이상 있어야 하는 PRD 단계의 확정. 확정한 뒤에도 PRD 단계에 머물러 결과물을 내려받는다. 버전을 다 읽기 전에는 비워 둔다. */
export function ConfirmPrd(props: SlotProps): ReactNode {
  const prd = usePrd();
  const isConfirmed = stageIn(props.instance, props.stage)?.state === "confirmed";
  // 확정한 PRD 는 펼쳐져 있어, 읽지 못했을 때도 대화로 돌아갈 길을 남긴다.
  if (prd.reading.kind === "failed" && isConfirmed) return <UnfoldingButton />;
  if (prd.reading.kind !== "read") return null;
  return (
    <>
      <ConfirmStage {...props} todo={todoBeforeConfirming(prd)} movesOn={false} />
      {isConfirmed && <PrdDownloads instanceId={props.instance.id} />}
    </>
  );
}

/** 확정하기 전에 할 일. 확정되는 것은 최신 버전이라, 그것을 보고 있을 때만 확정하게 한다. */
function todoBeforeConfirming({ reading, making, viewed }: ReturnType<typeof usePrd>): string | null {
  const latest = reading.kind === "read" ? reading.latest : null;
  if (latest === null) return "PRD 를 쓰면 확정할 수 있습니다.";
  if (making !== null) return "PRD 를 다 쓴 뒤에 확정할 수 있습니다.";
  if (viewed.isLatest) return null;
  return `최신 버전(버전 ${latest.number})을 고르면 확정할 수 있습니다.`;
}
