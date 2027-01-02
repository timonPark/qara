import type { Failure } from "../../failure";
import type { StageAddress } from "../stage-address";
import { findMaking, type StartedMaking } from "./use-ongoing";

/** 단계의 결과물을 어디까지 읽었는가. `Work` 는 그 단계가 읽는 것이다. */
export type Reading<Work> =
  | { readonly kind: "reading" }
  | { readonly kind: "failed"; readonly failure: Failure }
  | ({ readonly kind: "read" } & Work);

/** 연 단계에서 읽은 것. */
type Opened<Work> = {
  readonly reading: Reading<Work>;
  /** 서버에서 이미 시작된 만들기. 없거나 알 수 없으면 `null` 이다. */
  readonly started: StartedMaking | null;
};

/** 만드는 중인지 먼저 보고 결과물을 읽는다. 거꾸로 하면 그사이 끝난 만들기의 결과물을 놓친다. */
export async function openStage<Work>(
  address: StageAddress,
  open: (instanceId: number) => Promise<Reading<Work>>,
  signal: AbortSignal,
): Promise<Opened<Work>> {
  const started = await findMaking(address, signal);
  // 만드는 중인지 모르는 채로 만드는 버튼을 보이지 않는다.
  if (started?.first.event === "refused") {
    return { reading: { kind: "failed", failure: started.first.data }, started: null };
  }
  return { reading: await open(address.instanceId), started };
}
