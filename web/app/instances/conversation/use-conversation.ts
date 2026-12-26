import { useEffect, useRef, useState } from "react";
import type { Failure } from "../../failure";
import { takeFirstAnswer } from "./first-answer";
import { afterNotice, type Talk, talkFrom, waiting, withMine } from "./talk";
import { readTalk, type StageAddress, type TalkNotice } from "./talk-api";

/** 대화에서 한 일을 그 단계가 처리하는 방법. */
export type Handling = {
  /** 보낸 말을 처리한다. */
  readonly say: (
    address: StageAddress,
    body: string,
    signal: AbortSignal,
  ) => AsyncIterable<TalkNotice>;
  /** 마지막 말의 답을 받는다. 사람의 말은 더하지 않는다. */
  readonly answerLast: (address: StageAddress, signal: AbortSignal) => AsyncIterable<TalkNotice>;
};

/** 대화를 어디까지 읽었는가. */
type Reading =
  | { readonly kind: "reading" }
  | { readonly kind: "failed"; readonly failure: Failure }
  | { readonly kind: "read"; readonly talk: Talk };

type ConversationState = {
  readonly reading: Reading;
  /** 말을 보낸다. 보내지 못했으면 거짓이다. */
  readonly say: (talk: Talk, body: string) => Promise<boolean>;
};

/** 바뀐 것을 화면에 보인다. */
type Show = (reading: Reading) => void;

/** 대화를 읽고, 말을 보내고, 답을 오는 대로 받는다. 화면을 벗어나면 멈춘다. */
export function useConversation(address: StageAddress, handling: Handling): ConversationState {
  const { instanceId, stage } = address;
  const [reading, setReading] = useState<Reading>({ kind: "reading" });
  const leaving = useRef(new AbortController());
  useEffect(() => {
    const controller = new AbortController();
    leaving.current = controller;
    void open({ instanceId, stage }, handling, setReading, controller.signal);
    return () => controller.abort();
  }, [instanceId, stage, handling]);
  async function say(talk: Talk, body: string): Promise<boolean> {
    const notices = handling.say(address, body, leaving.current.signal);
    const refusal = await receive(withMine(talk, body), notices, setReading);
    if (refusal === null) return true;
    // 거절된 말은 서버에 남지 않았으므로 대화에서도 뺀다.
    setReading({ kind: "read", talk: { ...talk, trouble: { kind: "unsent", failure: refusal } } });
    return false;
  }
  return { reading, say };
}

/** 대화를 보여 주고, 막 만든 인스턴스면 첫 말의 답을 받는다. 그 밖에 열 때는 저절로 AI 를 부르지 않는다. */
async function open(
  address: StageAddress,
  { answerLast }: Handling,
  show: Show,
  signal: AbortSignal,
): Promise<void> {
  const read = await readTalk(address);
  if (signal.aborted) return;
  const isNew = takeFirstAnswer(address.instanceId);
  if (!read.ok) return show({ kind: "failed", failure: read.failure });
  const talk = talkFrom(read.value);
  show({ kind: "read", talk });
  if (isNew && talk.lines.at(-1)?.speaker === "person") {
    await receive(talk, answerLast(address, signal), show);
  }
}

/** 이 대화의 마지막 말에 대한 답을 오는 대로 보여 준다. 시작하기도 전에 거절됐으면 그 이유를 돌려준다. */
async function receive(
  before: Talk,
  notices: AsyncIterable<TalkNotice>,
  show: Show,
): Promise<Failure | null> {
  let talk = waiting(before);
  show({ kind: "read", talk });
  for await (const notice of notices) {
    talk = afterNotice(talk, notice);
    show({ kind: "read", talk });
    if (notice.event === "refused") return notice.data;
  }
  return null;
}
