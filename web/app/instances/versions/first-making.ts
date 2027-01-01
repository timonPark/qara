import { instancePath } from "../../paths";
import type { StageKind } from "../../stages";
import type { StageAddress } from "../stage-address";

/** 확정하면 다음 단계의 첫 버전을 저절로 만들기 시작하는 단계와, 그 다음 단계. */
const MAKES_AFTER: Partial<Readonly<Record<StageKind, StageKind>>> = {
  definition: "prototype",
  prototype: "prd",
};

/** 확정해서 넘어가는 중인 단계. 새로 고치거나 주소로 열면 남지 않도록 화면의 메모리에만 둔다. */
let arriving: StageAddress | null = null;

/** 이 단계를 확정해 `next` 로 넘어간다고 적어 둔다. 넘어간 단계에 버전이 없으면 만들기를 저절로 시작한다. */
export function expectFirstMaking({ instanceId, stage }: StageAddress, next: StageKind): void {
  arriving = MAKES_AFTER[stage] === next ? { instanceId, stage: next } : null;
}

/** 단계 막대를 눌러 다른 단계로 가면 적어 둔 것을 지운다. 나중에 그 단계를 열 때 저절로 시작하지 않는다. */
export function forgetFirstMaking(): void {
  arriving = null;
}

/**
 * 확정해서 막 넘어온 단계인가. 읽으면 지워져, 그 뒤에 여는 화면은 저절로 AI 를 부르지 않는다.
 * 넘어가기 전에 목록으로 갔다가 목록에서 열면 주소에 단계가 없으므로, 확정이 연 주소인지도 본다.
 */
export function takeFirstMaking({ instanceId, stage }: StageAddress): boolean {
  const arrived = arriving;
  arriving = null;
  const isExpected = arrived?.instanceId === instanceId && arrived.stage === stage;
  return isExpected && window.location.pathname === instancePath(instanceId, stage);
}
