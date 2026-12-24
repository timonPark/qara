import { useRouter } from "next/navigation";
import { useState } from "react";
import type { Failure } from "../../failure";

type ChoiceProps<Value> = {
  /** 지금 화면에 골라져 있는 것. */
  readonly chosen: Value;
  /** 화면에 이것이 골라진 것으로 보여 준다. */
  readonly show: (value: Value) => void;
  /** 서버에 저장한다. 막혔으면 이유를 돌려준다. */
  readonly save: (value: Value) => Promise<Failure | null>;
};

type Choice<Value> = {
  /** 고른 것을 저장하는 중인가. */
  readonly choosing: boolean;
  /** 마지막으로 고른 것을 저장하지 못한 이유. */
  readonly failure: Failure | null;
  readonly choose: (value: Value) => Promise<void>;
};

/** 고르면 바로 저장되는 것 하나. 먼저 보여 주고, 저장하지 못하면 되돌린다. 한 번에 하나만 저장한다. */
export function useChoice<Value>({ chosen, show, save }: ChoiceProps<Value>): Choice<Value> {
  const { refresh } = useRouter();
  const [choosing, setChoosing] = useState(false);
  const [failure, setFailure] = useState<Failure | null>(null);
  async function choose(value: Value): Promise<void> {
    if (choosing) return;
    setChoosing(true);
    show(value);
    const found = await save(value);
    // 화면도 새로 받는다. 뒤로 가기로 돌아왔을 때 저장하기 전의 화면이 되살아나지 않게 한다.
    if (found === null) refresh();
    else show(chosen);
    setFailure(found);
    setChoosing(false);
  }
  return { choosing, failure, choose };
}
