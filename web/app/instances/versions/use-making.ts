import { useMemo } from "react";
import type { Notice } from "../../notices";
import type { TalkNotice } from "../conversation/talk-api";
import type { Handling } from "../conversation/use-conversation";
import {
  followOther,
  isBusy,
  type OngoingState,
  type Place,
  settle,
  settleStarted,
  useOngoing,
  watchStarted,
  type Workshop,
} from "../making/use-ongoing";
import { type Basis, type BasisName, makeVersion, nameOf } from "./versions-api";

/** 만드는 중인 버전. */
type Making = {
  /** 지금까지 받은 글자 수. */
  readonly written: number;
  /** 남아 있던 피드백으로 다시 만드는 중인가. */
  readonly retrying: boolean;
};

/** 버전을 만드는 방법과, 만들고 있는 모습. */
export type MakingState = Pick<OngoingState, "trouble" | "stopAsked" | "stop" | "follow"> & {
  /** 만드는 중이 아니면 없다. */
  readonly making: Making | null;
  /** 만드는 중이거나 마지막으로 만든 것이, 버전이 있는데 앞 단계의 내용으로 다시 만든 것인가. */
  readonly remaking: boolean;
  /** 대화창의 말 없이 만든다. */
  readonly make: (basis: Basis) => Promise<void>;
  /** 대화창에서 보낸 말을 피드백으로 받아 만든다. 그릴 때마다 새로 만들지 않는다. */
  readonly giveFeedback: Handling["say"];
};

/** 이 단계의 버전을 만든다. */
export function useMaking(place: Place): MakingState {
  const { workshop, ongoing, basis, ...state } = useOngoing(place);
  const makers = useMemo(() => makersIn(workshop), [workshop]);
  const making = ongoing && { written: ongoing.done, retrying: isNamed(basis, "retry") };
  return { ...state, making, remaking: isNamed(basis, "remake"), ...makers };
}

/** 무엇으로 만드는지가 이것인가. 이어서 볼 때의 이름은 서버의 `Basis` 와의 약속이다. */
function isNamed(basis: string | null, name: BasisName): boolean {
  return basis === name;
}

/** 이곳에서 만드는 방법. */
function makersIn(workshop: Workshop): Pick<MakingState, "make" | "giveFeedback"> {
  return {
    make: async (basis) => settleStarted(workshop, await start(workshop, basis)),
    giveFeedback: (_address, feedback) => giveFeedback(workshop, feedback),
  };
}

/** 만들기를 시작해, 만드는 동안 받은 글자 수를 보이고 마지막 알림을 돌려준다. 화면을 벗어났으면 없다. */
function start(workshop: Workshop, basis: Basis): Promise<Notice | null> {
  const notices = makeVersion(workshop, basis, workshop.leaving.current.signal);
  return watchStarted(workshop, notices, nameOf(basis));
}

/** 피드백으로 만들며, 대화에는 그 말이 남았는지만 알린다. 나머지는 결과물 자리가 보인다. */
async function* giveFeedback(workshop: Workshop, feedback: string): AsyncGenerator<TalkNotice> {
  const end = await start(workshop, { feedback });
  if (isUnheard(end)) {
    if (isBusy(end)) void followOther(workshop);
    else workshop.showOngoing(null);
    return yield end;
  }
  // 말이 남은 것부터 보인 뒤에 대화를 다시 읽는다. 거꾸로 하면 새로 읽은 대화를 옛것이 덮는다.
  yield { event: "left" };
  await settle(workshop, end);
}

/** 거절된 알림. */
type Refused = Extract<Notice, { readonly event: "refused" }>;

/** 피드백이 대화에 남지도 못하고 거절됐는가. 시작할 조건이 안 돼 거절된 피드백은 대화에 남는다. */
function isUnheard(end: Notice | null): end is Refused {
  return end?.event === "refused" && end.data !== "not-ready";
}
