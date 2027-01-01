import {
  type Dispatch,
  type RefObject,
  type SetStateAction,
  useEffect,
  useRef,
  useState,
} from "react";
import type { Failure } from "../../failure";
import type { StageAddress } from "../stage-address";
import { takeFirstAnswer } from "./first-answer";
import {
  afterNotice,
  lacksAnswer,
  type Talk,
  talkFrom,
  unasked,
  waiting,
  waitingAgain,
  withMine,
} from "./talk";
import { readTalk, type TalkNotice } from "./talk-api";

/** 대화에서 한 일을 그 단계가 처리하는 방법. */
export type Handling = {
  /** 보낸 말을 처리한다. */
  readonly say: (
    address: StageAddress,
    body: string,
    signal: AbortSignal,
  ) => AsyncIterable<TalkNotice>;
  /** 마지막 말의 답을 받는다. 사람의 말은 더하지 않는다. 없으면 이 단계에서는 "답 다시 받기"가 보이지 않는다. */
  readonly answerLast?: (address: StageAddress, signal: AbortSignal) => AsyncIterable<TalkNotice>;
};

/** 대화를 어디까지 읽었는가. */
export type Reading =
  | { readonly kind: "reading" }
  | { readonly kind: "failed"; readonly failure: Failure }
  | { readonly kind: "read"; readonly talk: Talk };

type ConversationState = {
  readonly reading: Reading;
  /** 말을 보낸다. 보내지 못했으면 거짓이다. */
  readonly say: (talk: Talk, body: string) => Promise<boolean>;
  /** 마지막 내 말의 답을 다시 받는다. 이 단계가 다시 받기를 껐으면 없다. */
  readonly retry: Retry | null;
};

/** 이 대화의 마지막 내 말에 대한 답을 다시 받는다. */
export type Retry = (talk: Talk) => Promise<void>;

/** 바뀐 것을 화면에 보인다. */
type Show = (reading: Reading) => void;

/** 바뀐 것을 화면에 보인다. 지금 보이는 것을 보고 정할 수도 있다. */
type ShowFrom = Dispatch<SetStateAction<Reading>>;

/** 대화를 읽고, 말을 보내고, 답을 오는 대로 받는다. 화면을 벗어나면 멈춘다. `revision` 이 바뀌면 대화를 다시 읽는다. */
export function useConversation(
  address: StageAddress,
  handling: Handling,
  revision: number,
): ConversationState {
  const [reading, setReading] = useState<Reading>({ kind: "reading" });
  const leaving = useOpening({ ...address, handling, revision }, setReading);
  const say: ConversationState["say"] = (talk, body) =>
    sayTo(talk, body, handling.say(address, body, leaving.current.signal), setReading);
  const { answerLast } = handling;
  const retry: Retry = (talk) => {
    const { signal } = leaving.current;
    return answer(waitingAgain(talk), { address, answerLast, show: setReading, signal });
  };
  return { reading, say, retry: answerLast ? retry : null };
}

/** 무엇이 바뀌면 대화를 다시 여는가. */
type Opening = StageAddress & { readonly handling: Handling; readonly revision: number };

/** 대화를 열고, 화면을 벗어나면 끊는 것을 돌려준다. */
function useOpening(opening: Opening, show: ShowFrom): RefObject<AbortController> {
  const { instanceId, stage, handling, revision } = opening;
  const leaving = useRef(new AbortController());
  useEffect(() => {
    const controller = new AbortController();
    leaving.current = controller;
    void open({ instanceId, stage }, handling, show, controller.signal);
    return () => controller.abort();
  }, [instanceId, stage, handling, revision, show]);
  return leaving;
}

/** 대화를 보여 주고, 막 만든 인스턴스면 첫 말의 답을 받는다. 그 밖에 열 때는 저절로 AI 를 부르지 않는다. */
async function open(
  address: StageAddress,
  { answerLast }: Handling,
  show: ShowFrom,
  signal: AbortSignal,
): Promise<void> {
  const reading = await read(address);
  if (signal.aborted) return;
  const isNew = takeFirstAnswer(address.instanceId);
  show((shown) => keepingShown(shown, reading));
  if (isNew && reading.kind === "read" && lacksAnswer(reading.talk)) {
    await answer(waiting(reading.talk), { address, answerLast, show, signal });
  }
}

/** 새로 읽은 것. 다시 읽다가 실패했으면 보이던 대화와 적던 말을 남긴다. 보내지 못한 말은 아직 입력창에 있으니, 그 까닭도 남긴다. */
function keepingShown(shown: Reading, reading: Reading): Reading {
  if (shown.kind !== "read") return reading;
  if (reading.kind !== "read") return shown;
  const { trouble } = shown.talk;
  return trouble?.kind === "unsent" ? { ...reading, talk: { ...reading.talk, trouble } } : reading;
}

/** 남아 있는 대화를 읽는다. */
async function read(address: StageAddress): Promise<Reading> {
  const saved = await readTalk(address);
  if (!saved.ok) return { kind: "failed", failure: saved.failure };
  return { kind: "read", talk: talkFrom(saved.value) };
}

/** 내 말을 더하고 답을 보여 준다. 거절된 말은 서버에 남지 않았으므로 대화에서도 빼고 거짓을 돌려준다. */
async function sayTo(
  talk: Talk,
  body: string,
  notices: AsyncIterable<TalkNotice>,
  show: Show,
): Promise<boolean> {
  const refusal = await receive(waiting(withMine(talk, body)), notices, show);
  if (refusal === null) return true;
  show({ kind: "read", talk: { ...talk, trouble: { kind: "unsent", failure: refusal } } });
  return false;
}

/** 마지막 내 말의 답을 받는 데 필요한 것. */
type Asking = Pick<Handling, "answerLast"> & {
  readonly address: StageAddress;
  readonly show: Show;
  readonly signal: AbortSignal;
};

/** 기다리기 시작한 이 대화에 마지막 내 말의 답을 보여 준다. 다른 창에서 이미 답을 받았으면 대화를 다시 읽는다. */
async function answer(before: Talk, { answerLast, address, show, signal }: Asking): Promise<void> {
  if (answerLast === undefined) return;
  const refusal = await receive(before, answerLast(address, signal), show);
  if (refusal === null) return;
  const again = refusal === "nothing-to-answer" ? await read(address) : null;
  if (signal.aborted) return;
  if (again?.kind === "read") return show(again);
  // 다시 읽지 못해도 보이던 대화와 적던 말은 남긴다.
  show({ kind: "read", talk: unasked(before, again?.kind === "failed" ? again.failure : refusal) });
}

/** 답을 기다리기 시작한 이 대화에 답을 오는 대로 보여 준다. 시작하기도 전에 거절됐으면 그 이유를 돌려준다. */
async function receive(
  before: Talk,
  notices: AsyncIterable<TalkNotice>,
  show: Show,
): Promise<Failure | null> {
  let talk = before;
  show({ kind: "read", talk });
  for await (const notice of notices) {
    if (notice.event === "refused") return notice.data;
    talk = afterNotice(talk, notice);
    show({ kind: "read", talk });
  }
  return null;
}
