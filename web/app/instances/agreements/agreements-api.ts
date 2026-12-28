import { getJson, type Result, sendJson } from "../../send-json";
import type { StageKind } from "../../stages";
import type { StageAddress } from "../conversation/talk-api";

/** 합의의 상태. 버린 합의도 지워지지 않고 남는다. */
export type AgreementState = "agreed" | "discarded";

/** 합의가 나온 제안. 어느 AI 의 말의 몇 번째인가. */
export type Origin = { readonly message_id: number; readonly proposal_no: number };

/** AI 의 말에 든 제안 하나. */
export type Proposal = {
  readonly origin: Origin;
  readonly text: string;
  /** 대화를 읽었을 때의 상태. 합의한 적이 없으면 `proposed` 다. */
  readonly state: AgreementState | "proposed";
};

/** 합의 하나. */
export type Agreement = Origin & {
  readonly id: number;
  readonly body: string;
  readonly state: AgreementState;
};

/** 합의를 바꾼 답. */
export type Changed = {
  readonly agreement: Agreement;
  /** 이 단계의 확정이 풀렸는가. */
  readonly unconfirmed: boolean;
  /** 다시 확인이 표시된 뒤 단계들. */
  readonly recheck: readonly StageKind[];
};

/** 이 단계의 합의를 기록한 순서대로 읽는다. 버린 것도 들어 있다. */
export function readAgreements(address: StageAddress): Promise<Result<readonly Agreement[]>> {
  return getJson(pathOf(address));
}

/** 이 제안을 합의로 기록한다. */
export async function recordAgreement(
  address: StageAddress,
  { message_id, proposal_no }: Origin,
): Promise<Result<Changed>> {
  return changed(await sendJson("POST", pathOf(address), { message_id, proposal_no }));
}

/** 합의를 어떻게 바꿀지. 문장을 고치거나, 버리거나 되살린다. */
export type Change = { readonly body: string } | { readonly state: AgreementState };

/** 이 번호의 합의를 바꾼다. */
export async function changeAgreement(
  { instanceId }: StageAddress,
  id: number,
  change: Change,
): Promise<Result<Changed>> {
  const path = `/api/instances/${instanceId}/agreements/${id}`;
  return changed(await sendJson("PATCH", path, change));
}

/** 합의를 바꾼 답을 읽는다. */
async function changed(answer: Result<Response>): Promise<Result<Changed>> {
  return answer.ok ? { ok: true, value: await answer.value.json() } : answer;
}

/** 이 단계의 합의의 주소. */
function pathOf({ instanceId, stage }: StageAddress): string {
  return `/api/instances/${instanceId}/stages/${stage}/agreements`;
}
