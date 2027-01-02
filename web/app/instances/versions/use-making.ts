import { type RefObject, useMemo, useState } from "react";
import type { Failure } from "../../failure";
import type { Notice, TaskFailure } from "../../notices";
import type { TalkNotice } from "../conversation/talk-api";
import type { Handling } from "../conversation/use-conversation";
import type { StageAddress } from "../stage-address";
import {
  type Basis,
  type BasisName,
  makeVersion,
  nameOf,
  stopMaking,
  watchMaking,
} from "./versions-api";

/** 만드는 중인 버전. */
export type Making = {
  /** 지금까지 받은 글자 수. */
  readonly written: number;
  /** 남아 있던 피드백으로 다시 만드는 중인가. */
  readonly retrying: boolean;
};

/** 마지막으로 만들지 못한 까닭. 시작하기도 전에 거절됐거나, 만들다가 실패했다. */
export type MakeTrouble =
  | { readonly kind: "refused"; readonly failure: Failure }
  | { readonly kind: "failed"; readonly failure: TaskFailure };

/** 버전을 만드는 방법과, 만들고 있는 모습. */
export type MakingState = {
  /** 만드는 중이 아니면 없다. */
  readonly making: Making | null;
  readonly trouble: MakeTrouble | null;
  /** 만드는 중이거나 마지막으로 만든 것이, 버전이 있는데 앞 단계의 내용으로 다시 만든 것인가. */
  readonly remaking: boolean;
  /** 마지막 만들기를 이 화면에서 멈추라고 했는가. */
  readonly stopAsked: boolean;
  /** 대화창의 말 없이 만든다. */
  readonly make: (basis: Basis) => Promise<void>;
  /** 만들기를 멈춘다. 멈추지 못했으면 까닭을 돌려준다. */
  readonly stop: () => Promise<Failure | null>;
  /** 대화창에서 보낸 말을 피드백으로 받아 만든다. 그릴 때마다 새로 만들지 않는다. */
  readonly giveFeedback: Handling["say"];
  /** 이미 시작된 만들기를 이어서 보인다. 그릴 때마다 새로 만들지 않는다. */
  readonly follow: (started: StartedMaking) => Promise<void>;
};

/** 서버에서 이미 시작된 만들기. 만드는 중이거나, 실패로 끝났다. */
export type StartedMaking = {
  /** 지금까지의 진행이나, 만들지 못한 까닭. */
  readonly first: Notice;
  /** 그 뒤에 오는 알림들. */
  readonly rest: AsyncIterable<Notice>;
};

/** 서버에서 이미 시작된 만들기를 찾는다. 없으면 `null` 이다. */
export async function findMaking(
  address: StageAddress,
  signal: AbortSignal,
): Promise<StartedMaking | null> {
  const rest = watchMaking(address, signal);
  const first = await rest.next();
  return first.done ? null : { first: first.value, rest };
}

/** 만드는 데 필요한 것. */
type Place = StageAddress & {
  /** 화면을 벗어나면 보는 것을 멈춘다. 만들기는 서버에서 이어진다. */
  readonly leaving: RefObject<AbortController>;
  /** 버전과 대화를 다시 읽는다. 그릴 때마다 새로 만들지 않은 것을 준다. */
  readonly readAgain: () => Promise<void>;
  /** 단계의 상태를 새로 받는다. 그릴 때마다 새로 만들지 않은 것을 준다. */
  readonly refreshStages: () => void;
};

/** 만드는 곳과, 만드는 모습을 화면에 보이는 방법. */
type Workshop = Place & {
  readonly showMaking: (making: Making | null) => void;
  readonly showTrouble: (trouble: MakeTrouble | null) => void;
  readonly setRemaking: (remaking: boolean) => void;
  readonly setStopAsked: (stopAsked: boolean) => void;
};

/** 이 단계의 버전을 만든다. */
export function useMaking(place: Place): MakingState {
  const { instanceId, stage, leaving, readAgain, refreshStages } = place;
  const [making, showMaking] = useState<Making | null>(null);
  const [trouble, showTrouble] = useState<MakeTrouble | null>(null);
  const [remaking, setRemaking] = useState(false);
  const [stopAsked, setStopAsked] = useState(false);
  const makers = useMemo(() => {
    const shown = { showMaking, showTrouble, setRemaking, setStopAsked };
    return makersIn({ instanceId, stage, leaving, readAgain, refreshStages, ...shown });
  }, [instanceId, stage, leaving, readAgain, refreshStages]);
  return { making, trouble, remaking, stopAsked, ...makers };
}

/** 이곳에서 만들고, 이어서 보고, 멈추는 방법. */
function makersIn(workshop: Workshop): Pick<MakingState, "make" | "stop" | "giveFeedback" | "follow"> {
  return {
    make: (basis) => make(workshop, basis),
    stop: () => {
      workshop.setStopAsked(true);
      return stopMaking(workshop);
    },
    giveFeedback: (_address, feedback) => giveFeedback(workshop, feedback),
    follow: (started) => follow(workshop, started),
  };
}

/** 대화창의 말 없이 만든다. */
async function make(workshop: Workshop, basis: Basis): Promise<void> {
  const end = await start(workshop, basis);
  if (isBusy(end)) await followOther(workshop);
  else await settle(workshop, end);
}

/** 만들기를 시작해, 만드는 동안 받은 글자 수를 보이고 마지막 알림을 돌려준다. 화면을 벗어났으면 없다. */
function start(workshop: Workshop, basis: Basis): Promise<Notice | null> {
  const notices = makeVersion(workshop, basis, workshop.leaving.current.signal);
  return watch(workshop, tellingStart(notices, workshop.refreshStages), nameOf(basis));
}

/** 알림을 그대로 넘기되, 서버가 만들기를 시작했으면 알린다. 그 전에 단계의 상태를 읽으면 아직 만드는 중이 아니다. */
async function* tellingStart(notices: AsyncGenerator<Notice>, tell: () => void): AsyncGenerator<Notice> {
  const first = await notices.next();
  if (first.done) return;
  if (first.value.event === "progress") tell();
  yield first.value;
  yield* notices;
}

/** 만드는 동안 받은 글자 수를 보이고, 마지막 알림을 돌려준다. 화면을 벗어났으면 없다. */
async function watch(
  workshop: Workshop,
  notices: AsyncIterable<Notice>,
  basis: BasisName,
  written = 0,
): Promise<Notice | null> {
  const retrying = basis === "retry";
  workshop.setRemaking(basis === "remake");
  workshop.setStopAsked(false);
  workshop.showTrouble(null);
  workshop.showMaking({ written, retrying });
  for await (const notice of notices) {
    if (notice.event !== "progress") return notice;
    workshop.showMaking({ written: notice.data.done ?? 0, retrying });
  }
  return null;
}

/** 이미 시작된 만들기를 끝까지 보인다. 실패로 끝나 있으면 그 까닭을 보인다. */
async function follow(workshop: Workshop, { first, rest }: StartedMaking): Promise<void> {
  if (first.event === "progress") {
    // 뒤로 가기로 되살린 화면처럼, 만들기 전에 받은 상태가 보이고 있을 수 있다.
    workshop.refreshStages();
    const { basis, done } = first.data;
    return settle(workshop, await watch(workshop, rest, basisIn(basis), done));
  }
  if (first.event === "failed") workshop.setRemaking(first.data.basis === "remake");
  await settle(workshop, first);
}

/** 서버가 알려 준, 무엇으로 만드는지의 이름. 이름은 서버의 `Basis` 와의 약속이다. */
function basisIn(name: string | undefined): BasisName {
  return (name ?? "first") as BasisName;
}

/** 다른 창에서 시작한 만들기를 이어서 보인다. 이 창은 옛것이라, 그사이 생긴 버전과 보낸 피드백부터 다시 읽는다. */
async function followOther(workshop: Workshop): Promise<void> {
  const { signal } = workshop.leaving.current;
  const started = await findMaking(workshop, signal);
  if (signal.aborted) return;
  await workshop.readAgain();
  if (started !== null) await follow(workshop, started);
  else workshop.showMaking(null);
}

/** 만들기를 끝낸다. 만들어졌으면 다시 읽고, 아니면 까닭을 보인다. 사람이 멈췄으면 까닭이 없다. */
async function settle(workshop: Workshop, end: Notice | null): Promise<void> {
  // 화면을 벗어났다. 같은 화면을 다시 열었을 수 있어, 거기서 보이는 것을 지우지 않는다.
  if (end === null) return;
  const { readAgain, showMaking, showTrouble } = workshop;
  if (isMade(end)) await readAgain();
  else showTrouble(troubleIn(end));
  showMaking(null);
}

/** 피드백으로 만들며, 대화에는 그 말이 남았는지만 알린다. 나머지는 결과물 자리가 보인다. */
async function* giveFeedback(workshop: Workshop, feedback: string): AsyncGenerator<TalkNotice> {
  const end = await start(workshop, { feedback });
  if (isUnheard(end)) {
    if (isBusy(end)) void followOther(workshop);
    else workshop.showMaking(null);
    return yield end;
  }
  // 말이 남은 것부터 보인 뒤에 대화를 다시 읽는다. 거꾸로 하면 새로 읽은 대화를 옛것이 덮는다.
  yield { event: "left" };
  await settle(workshop, end);
}

/** 거절된 알림. */
type Refused = Extract<Notice, { readonly event: "refused" }>;

/** 이 단계에서 이미 만드는 중이라 거절됐는가. 다른 창에서 시작한 것이다. */
function isBusy(end: Notice | null): boolean {
  return end?.event === "refused" && end.data === "busy";
}

/** 피드백이 대화에 남지도 못하고 거절됐는가. 시작할 조건이 안 돼 거절된 피드백은 대화에 남는다. */
function isUnheard(end: Notice | null): end is Refused {
  return end?.event === "refused" && end.data !== "not-ready";
}

/** 다른 창에서 먼저 만들어 거절된 까닭. 첫 버전이 이미 있거나, 남아 있던 피드백이 이미 버전이 됐다. */
const MADE_ELSEWHERE: readonly Failure[] = ["has-versions", "nothing-to-answer"];

/** 만들려던 버전이 있다는 알림인가. 다른 창에서 먼저 만들어 거절된 것도 그렇다. */
function isMade(end: Notice): boolean {
  if (end.event === "refused") return MADE_ELSEWHERE.includes(end.data);
  return end.event === "done";
}

/** 이 알림에 담긴, 만들지 못한 까닭. 실패를 알리는 것이 아니면 없다. */
function troubleIn(end: Notice): MakeTrouble | null {
  if (end.event === "refused") return { kind: "refused", failure: end.data };
  return end.event === "failed" ? { kind: "failed", failure: end.data } : null;
}
