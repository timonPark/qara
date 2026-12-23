import { type FormEvent, useState } from "react";

export type Submission<Problem> = {
  readonly busy: boolean;
  readonly problem: Problem | null;
  readonly clearProblem: () => void;
  readonly onSubmit: (event: FormEvent<HTMLFormElement>) => Promise<void>;
};

/** 보내고, 막혔으면 이유를 돌려준다. `null` 이면 잘돼서 다른 화면으로 넘어가는 중이다. */
export type Send<Problem> = (form: HTMLFormElement) => Promise<Problem | null>;

/** 폼을 한 번에 하나씩 보내고, 막힌 이유를 들고 있는다. */
export function useSubmit<Problem>(send: Send<Problem>): Submission<Problem> {
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<Problem | null>(null);
  async function onSubmit(event: FormEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (busy) return;
    setBusy(true);
    setProblem(null);
    const found = await send(event.currentTarget);
    setProblem(found);
    setBusy(found === null);
  }
  return { busy, problem, clearProblem: () => setProblem(null), onSubmit };
}
