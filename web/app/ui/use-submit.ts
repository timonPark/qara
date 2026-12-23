import { type FormEvent, useState } from "react";

export type Submission<Problem> = {
  readonly busy: boolean;
  readonly problem: Problem | null;
  /** 보낸 것이 잘됐고, 그 뒤로 고친 것이 없는가. */
  readonly done: boolean;
  readonly onSubmit: (event: FormEvent<HTMLFormElement>) => Promise<void>;
  /** 값을 고치면 부른다. 잘됐다는 글이 고친 값에도 통하는 것처럼 보이지 않게 한다. */
  readonly onInput: () => void;
};

type SubmitOptions<Problem> = {
  readonly initialProblem?: Problem | null;
  /** 잘된 뒤에도 이 화면에 머무는가. 아니면 화면이 넘어갈 때까지 보내는 중인 채로 둔다. */
  readonly stays?: boolean;
};

/** 보내고, 막혔으면 이유를 돌려준다. `null` 이면 잘된 것이다. */
export type Send<Problem> = (form: HTMLFormElement) => Promise<Problem | null>;

/** 폼을 한 번에 하나씩 보내고, 막힌 이유를 들고 있는다. */
export function useSubmit<Problem>(
  send: Send<Problem>,
  { initialProblem = null, stays = false }: SubmitOptions<Problem> = {},
): Submission<Problem> {
  const [busy, setBusy] = useState(false);
  const [done, setDone] = useState(false);
  const [problem, setProblem] = useState(initialProblem);
  async function onSubmit(event: FormEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (busy) return;
    setBusy(true);
    setProblem(null);
    setDone(false);
    const found = await send(event.currentTarget);
    setProblem(found);
    setDone(found === null);
    setBusy(found === null && !stays);
  }
  return { busy, problem, done, onSubmit, onInput: () => setDone(false) };
}
