import { useRouter } from "next/navigation";
import { useState } from "react";
import type { Failure } from "../../failure";
import { instancePath } from "../../paths";
import type { StageKind } from "../../stages";
import { useTellAftermath } from "../recheck/aftermath-frame";
import type { StageAddress } from "../stage-address";
import type { SlotProps } from "../stage-slots";
import { moveFocusTo } from "../use-moved-focus";
import { expectFirstMaking } from "../versions/first-making";
import { confirmStage } from "./confirm-api";

/** 어느 단계를 확정하고, 그 뒤에 어디로 가는가. */
export type Confirming = SlotProps & {
  /** 확정한 뒤 새 진행 단계로 넘어가는가. 아니면 확정한 단계에 머문다. */
  readonly movesOn?: boolean;
};

type ConfirmState = {
  readonly busy: boolean;
  /** 마지막으로 확정하지 못한 이유. */
  readonly failure: Failure | null;
  readonly confirm: () => Promise<void>;
};

/** 단계를 확정하고 다음에 볼 단계를 연다. 화면이 넘어갈 때까지 확정하는 중인 채로 둔다. */
export function useConfirm({ instance, stage, movesOn = true }: Confirming): ConfirmState {
  const router = useRouter();
  const tellAftermath = useTellAftermath();
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState<Failure | null>(null);
  async function confirm(): Promise<void> {
    setBusy(true);
    setFailure(null);
    const confirmed = await confirmStage({ instanceId: instance.id, stage });
    if (!confirmed.ok) {
      setFailure(confirmed.failure);
      return setBusy(false);
    }
    // 확정한 단계에 머물면 작업 화면이 그대로라, 앞서 알린 "확정이 풀렸어요"를 거둔다.
    tellAftermath({ unconfirmed: false, recheck: [] });
    const next = movesOn ? (confirmed.value.current?.kind ?? "design") : stage;
    prepareToOpen({ instanceId: instance.id, stage }, next);
    openRenewed(router, instancePath(instance.id, next));
  }
  return { busy, failure, confirm };
}

/** 확정한 단계에서 이 단계로 넘어갈 준비를 한다. */
function prepareToOpen(confirmed: StageAddress, next: StageKind): void {
  // 확정하는 버튼은 사라지므로, 키보드로 쓰는 사람이 처음부터 다시 오지 않게 초점을 옮긴다.
  if (next !== confirmed.stage) moveFocusTo(next);
  expectFirstMaking(confirmed, next);
}

/** 화면을 모두 새로 받으며 이 주소를 연다. 앞서 본 화면은 브라우저 메모리에 남아 있어, 뒤로 가도 확정한 것이 보이게 한다. */
function openRenewed(router: ReturnType<typeof useRouter>, path: string): void {
  router.push(path);
  router.refresh();
}
