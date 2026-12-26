import { useState } from "react";
import type { Failure } from "../../failure";

type Saving = {
  readonly busy: boolean;
  /** 마지막으로 저장하지 못한 이유. */
  readonly failure: Failure | null;
  /** 저장한다. 막혔으면 이유를 돌려준다. */
  readonly run: (save: () => Promise<Failure | null>) => Promise<Failure | null>;
};

/** 버튼 하나로 하는 저장. 하는 동안과 막힌 이유를 들고 있는다. */
export function useSave(): Saving {
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState<Failure | null>(null);
  async function run(save: () => Promise<Failure | null>): Promise<Failure | null> {
    setBusy(true);
    setFailure(null);
    const found = await save();
    setFailure(found);
    setBusy(false);
    return found;
  }
  return { busy, failure, run };
}
