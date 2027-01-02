import { type RefObject, useMemo, useState } from "react";
import type { Failure } from "../../failure";
import type { Notice, TaskFailure } from "../../notices";
import type { StageAddress } from "../stage-address";
import { stopMaking, watchMaking } from "./making-api";

/** 마지막으로 만들지 못한 까닭. 시작하기도 전에 거절됐거나, 만들다가 실패했다. */
export type MakeTrouble =
  | { readonly kind: "refused"; readonly failure: Failure }
  | { readonly kind: "failed"; readonly failure: TaskFailure };

/** 지금까지 한 만큼. 무엇을 세는지는 만드는 것마다 다르다. */
type Done = { readonly done: number };

/** 서버에서 만들고 있는 모습과, 그것을 이어 보고 멈추는 방법. */
export type OngoingState = {
  /** 만드는 중이 아니면 없다. */
  readonly ongoing: Done | null;
  readonly trouble: MakeTrouble | null;
  /** 만드는 중이거나 마지막으로 만든 것이 무엇으로 만든 것인가. 이름은 만드는 것마다 정한다. */
  readonly basis: string | null;
  /** 마지막 만들기를 이 화면에서 멈추라고 했는가. */
  readonly stopAsked: boolean;
  /** 만들기를 멈춘다. 멈추지 못했으면 까닭을 돌려준다. */
  readonly stop: () => Promise<Failure | null>;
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

/** 만드는 데 필요한 것. */
export type Place = StageAddress & {
  /** 화면을 벗어나면 보는 것을 멈춘다. 만들기는 서버에서 이어진다. */
  readonly leaving: RefObject<AbortController>;
  /** 결과물을 다시 읽는다. 그릴 때마다 새로 만들지 않은 것을 준다. */
  readonly readAgain: () => Promise<void>;
  /** 단계의 상태를 새로 받는다. 그릴 때마다 새로 만들지 않은 것을 준다. */
  readonly refreshStages: () => void;
};

/** 만드는 곳과, 만드는 모습을 화면에 보이는 방법. */
export type Workshop = Place & {
  readonly showOngoing: (ongoing: Done | null) => void;
  readonly showTrouble: (trouble: MakeTrouble | null) => void;
  readonly setBasis: (basis: string | null) => void;
  readonly setStopAsked: (stopAsked: boolean) => void;
};

/** 이 단계에서 만들고 있는 것을 보이고 멈춘다. 시작하는 것은 만드는 것마다 달라, 쓰는 쪽이 `workshop` 으로 한다. */
export function useOngoing(place: Place): OngoingState & { readonly workshop: Workshop } {
  const { instanceId, stage, leaving, readAgain, refreshStages } = place;
  const [ongoing, showOngoing] = useState<Done | null>(null);
  const [trouble, showTrouble] = useState<MakeTrouble | null>(null);
  const [basis, setBasis] = useState<string | null>(null);
  const [stopAsked, setStopAsked] = useState(false);
  const ways = useMemo(() => {
    const shown = { showOngoing, showTrouble, setBasis, setStopAsked };
    return waysIn({ instanceId, stage, leaving, readAgain, refreshStages, ...shown });
  }, [instanceId, stage, leaving, readAgain, refreshStages]);
  return { ongoing, trouble, basis, stopAsked, ...ways };
}

/** 이곳에서 만들고 있는 것을 이어서 보고 멈추는 방법. */
function waysIn(
  workshop: Workshop,
): Pick<OngoingState, "stop" | "follow"> & { readonly workshop: Workshop } {
  return {
    workshop,
    stop: () => {
      workshop.setStopAsked(true);
      return stopMaking(workshop);
    },
    follow: (started) => follow(workshop, started),
  };
}

/** 서버에서 이미 시작된 만들기를 찾는다. 없으면 `null` 이다. */
export async function findMaking(
  address: StageAddress,
  signal: AbortSignal,
): Promise<StartedMaking | null> {
  const rest = watchMaking(address, signal);
  const first = await rest.next();
  return first.done ? null : { first: first.value, rest };
}

/** 막 시작한 만들기의 진행을 보이고 마지막 알림을 돌려준다. 화면을 벗어났으면 없다. */
export function watchStarted(
  workshop: Workshop,
  notices: AsyncGenerator<Notice>,
  basis: string,
): Promise<Notice | null> {
  return watch(workshop, tellingStart(notices, workshop.refreshStages), basis);
}

/** 알림을 그대로 넘기되, 서버가 만들기를 시작했으면 알린다. 그 전에 단계의 상태를 읽으면 아직 만드는 중이 아니다. */
async function* tellingStart(notices: AsyncGenerator<Notice>, tell: () => void): AsyncGenerator<Notice> {
  const first = await notices.next();
  if (first.done) return;
  if (first.value.event === "progress") tell();
  yield first.value;
  yield* notices;
}

/** 만드는 동안의 진행을 보이고, 마지막 알림을 돌려준다. 화면을 벗어났으면 없다. */
async function watch(
  workshop: Workshop,
  notices: AsyncIterable<Notice>,
  basis: string | null,
  done = 0,
): Promise<Notice | null> {
  workshop.setBasis(basis);
  workshop.setStopAsked(false);
  workshop.showTrouble(null);
  workshop.showOngoing({ done });
  for await (const notice of notices) {
    if (notice.event !== "progress") return notice;
    workshop.showOngoing({ done: notice.data.done ?? 0 });
  }
  return null;
}

/** 이미 시작된 만들기를 끝까지 보인다. 실패로 끝나 있으면 그 까닭을 보인다. */
async function follow(workshop: Workshop, { first, rest }: StartedMaking): Promise<void> {
  if (first.event === "progress") {
    // 뒤로 가기로 되살린 화면처럼, 만들기 전에 받은 상태가 보이고 있을 수 있다.
    workshop.refreshStages();
    const { basis, done } = first.data;
    return settle(workshop, await watch(workshop, rest, basis ?? null, done));
  }
  if (first.event === "failed") workshop.setBasis(first.data.basis ?? null);
  await settle(workshop, first);
}

/** 막 시작한 만들기를 끝낸다. 다른 창에서 이미 만드는 중이라 거절됐으면 그것을 이어서 보인다. */
export async function settleStarted(workshop: Workshop, end: Notice | null): Promise<void> {
  if (isBusy(end)) await followOther(workshop);
  else await settle(workshop, end);
}

/** 다른 창에서 시작한 만들기를 이어서 보인다. 이 창은 옛것이라, 그사이 생긴 결과물과 보낸 피드백부터 다시 읽는다. */
export async function followOther(workshop: Workshop): Promise<void> {
  const { signal } = workshop.leaving.current;
  const started = await findMaking(workshop, signal);
  if (signal.aborted) return;
  await workshop.readAgain();
  if (started !== null) await follow(workshop, started);
  else workshop.showOngoing(null);
}

/** 만들기를 끝낸다. 만들어졌으면 다시 읽고, 아니면 까닭을 보인다. 사람이 멈췄으면 까닭이 없다. */
export async function settle(workshop: Workshop, end: Notice | null): Promise<void> {
  // 화면을 벗어났다. 같은 화면을 다시 열었을 수 있어, 거기서 보이는 것을 지우지 않는다.
  if (end === null) return;
  const { readAgain, showOngoing, showTrouble } = workshop;
  if (isMade(end)) await readAgain();
  else showTrouble(troubleIn(end));
  showOngoing(null);
}

/** 이 단계에서 이미 만드는 중이라 거절됐는가. 다른 창에서 시작한 것이다. */
export function isBusy(end: Notice | null): boolean {
  return end?.event === "refused" && end.data === "busy";
}

/** 다른 창에서 먼저 만들어 거절된 까닭. 첫 버전이 이미 있거나, 남아 있던 피드백이 이미 버전이 됐다. */
const MADE_ELSEWHERE: readonly Failure[] = ["has-versions", "nothing-to-answer"];

/** 만들려던 것이 있다는 알림인가. 다른 창에서 먼저 만들어 거절된 것도 그렇다. */
function isMade(end: Notice): boolean {
  if (end.event === "refused") return MADE_ELSEWHERE.includes(end.data);
  return end.event === "done";
}

/** 이 알림에 담긴, 만들지 못한 까닭. 실패를 알리는 것이 아니면 없다. */
function troubleIn(end: Notice): MakeTrouble | null {
  if (end.event === "refused") return { kind: "refused", failure: end.data };
  return end.event === "failed" ? { kind: "failed", failure: end.data } : null;
}
