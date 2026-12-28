import { useRouter } from "next/navigation";
import { type Dispatch, type SetStateAction, useEffect, useState } from "react";
import type { Failure } from "../../failure";
import type { Result } from "../../send-json";
import type { StageAddress } from "../conversation/talk-api";
import {
  type Agreement,
  type Change,
  type Changed,
  changeAgreement,
  type Origin,
  type Proposal,
  readAgreements,
  recordAgreement,
} from "./agreements-api";

/** 합의를 어디까지 읽었는가. */
type Reading =
  | { readonly kind: "reading" | "read" }
  | { readonly kind: "failed"; readonly failure: Failure };

/** 연 단계의 합의와, 그것을 바꾸는 방법. 바꾸는 방법은 막혔으면 이유를 돌려준다. */
export type StageAgreements = {
  readonly reading: Reading;
  /** 기록한 순서대로다. 버린 것도 들어 있다. */
  readonly all: readonly Agreement[];
  /** 이 제안을 합의로 기록한다. */
  readonly record: (origin: Origin) => Promise<Failure | null>;
  /** 이 번호의 합의를 바꾼다. */
  readonly change: (id: number, change: Change) => Promise<Failure | null>;
};

/** 이 단계의 합의를 읽고 바꾼다. */
export function useAgreements({ instanceId, stage }: StageAddress): StageAgreements {
  const { reading, all, setAll } = useReadAgreements({ instanceId, stage });
  const router = useRouter();
  /** 바뀐 합의를 화면에도 넣는다. 단계의 상태도 달라졌으면 서버에서 새로 받는다. */
  function take(changed: Result<Changed>): Failure | null {
    if (!changed.ok) return changed.failure;
    const { agreement, unconfirmed, recheck } = changed.value;
    setAll((before) => merge(before, [agreement]));
    if (unconfirmed || recheck.length > 0) router.refresh();
    return null;
  }
  const address = { instanceId, stage };
  return {
    reading,
    all,
    record: async (origin) => take(await recordAgreement(address, origin)),
    change: async (id, change) => take(await changeAgreement(address, id, change)),
  };
}

type ReadAgreements = Pick<StageAgreements, "reading" | "all"> & {
  readonly setAll: Dispatch<SetStateAction<readonly Agreement[]>>;
};

/** 화면을 열 때 이 단계의 합의를 읽어 온다. */
function useReadAgreements({ instanceId, stage }: StageAddress): ReadAgreements {
  const [reading, setReading] = useState<Reading>({ kind: "reading" });
  const [all, setAll] = useState<readonly Agreement[]>([]);
  useEffect(() => {
    void readAgreements({ instanceId, stage }).then((read) => {
      if (!read.ok) return setReading({ kind: "failed", failure: read.failure });
      // 읽는 사이에 바꾼 것이 있으면 그것이 새것이다.
      setAll((changed) => merge(read.value, changed));
      setReading({ kind: "read" });
    });
  }, [instanceId, stage]);
  return { reading, all, setAll };
}

/** 같은 번호의 합의를 새것으로 바꾼다. 번호는 기록한 순서라, 바뀐 합의도 원래 자리에 있다. */
function merge(before: readonly Agreement[], changed: readonly Agreement[]): readonly Agreement[] {
  const byId = new Map([...before, ...changed].map((agreement) => [agreement.id, agreement]));
  return [...byId.values()].sort((one, other) => one.id - other.id);
}

/** 이 제안이 지금 합의인가. 들고 있는 합의에 없으면 대화를 읽었을 때의 상태를 따른다. */
export function isAgreed(all: readonly Agreement[], { origin, state }: Proposal): boolean {
  const found = all.find(
    ({ message_id, proposal_no }) =>
      message_id === origin.message_id && proposal_no === origin.proposal_no,
  );
  return (found?.state ?? state) === "agreed";
}
