import type { ReactNode } from "react";
import { STAGE_NAMES, type StageKind } from "../../stages";
import { Alert } from "../../ui/alert";
import type { Aftermath } from "./aftermath";

type AftermathAlertProps = Aftermath & {
  /** 내용을 바꾼 단계. */
  readonly stage: StageKind;
  /** 바꾼 단계 자신에 다시 확인이 표시돼 있는가. 그러면 그 단계를 먼저 확정해야 뒤 단계를 확정할 수 있다. */
  readonly awaitsRecheck: boolean;
};

/** 단계의 내용을 바꾼 뒤 달라진 것과 할 일. 확정이 풀린 것은 먼저 할 일이라 앞에 적는다. */
export function AftermathAlert(props: AftermathAlertProps): ReactNode {
  const { stage, awaitsRecheck, unconfirmed, recheck } = props;
  const marked = `${recheck.map((kind) => STAGE_NAMES[kind]).join(", ")} 단계에 다시 확인을 표시했어요`;
  const changed = `${STAGE_NAMES[stage]} 단계`;
  const afterConfirm = `${changed}를 확정한 뒤 살펴봐 주세요.`;
  if (!unconfirmed) {
    const todo = awaitsRecheck ? afterConfirm : "표시된 단계를 열어 내용을 살펴보고 확정해 주세요.";
    return <Alert title={marked}><p>{todo}</p></Alert>;
  }
  return (
    <Alert title={`${changed}의 확정이 풀렸어요`}>
      <p>내용을 다시 정하고 확정해 주세요.</p>
      {recheck.length > 0 && <p>{marked}. {afterConfirm}</p>}
    </Alert>
  );
}
