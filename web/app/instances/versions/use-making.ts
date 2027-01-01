import { type RefObject, useMemo, useState } from "react";
import type { Failure } from "../../failure";
import type { Notice, TaskFailure } from "../../notices";
import type { TalkNotice } from "../conversation/talk-api";
import type { Handling } from "../conversation/use-conversation";
import type { StageAddress } from "../stage-address";
import { type Basis, isRemake, makeVersion } from "./versions-api";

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
  /** 대화창의 말 없이 만든다. */
  readonly make: (basis: Basis) => Promise<void>;
  /** 대화창에서 보낸 말을 피드백으로 받아 만든다. 그릴 때마다 새로 만들지 않는다. */
  readonly giveFeedback: Handling["say"];
};

/** 만드는 데 필요한 것. */
type Place = StageAddress & {
  /** 화면을 벗어나면 만들기를 멈춘다. */
  readonly leaving: RefObject<AbortController>;
  /** 버전과 대화를 다시 읽는다. 그릴 때마다 새로 만들지 않은 것을 준다. */
  readonly readAgain: () => Promise<void>;
};

/** 만드는 곳과, 만드는 모습을 화면에 보이는 방법. */
type Workshop = Place & {
  readonly showMaking: (making: Making | null) => void;
  readonly showTrouble: (trouble: MakeTrouble | null) => void;
  readonly setRemaking: (remaking: boolean) => void;
};

/** 이 단계의 버전을 만든다. */
export function useMaking({ instanceId, stage, leaving, readAgain }: Place): MakingState {
  const [making, showMaking] = useState<Making | null>(null);
  const [trouble, showTrouble] = useState<MakeTrouble | null>(null);
  const [remaking, setRemaking] = useState(false);
  const makers = useMemo(() => {
    const shown = { showMaking, showTrouble, setRemaking };
    const workshop = { instanceId, stage, leaving, readAgain, ...shown };
    return {
      make: async (basis: Basis) => settle(workshop, await run(workshop, basis)),
      giveFeedback: (_address: unknown, feedback: string) => giveFeedback(workshop, feedback),
    };
  }, [instanceId, stage, leaving, readAgain]);
  return { making, trouble, remaking, ...makers };
}

/** 만드는 동안 받은 글자 수를 보이고, 마지막 알림을 돌려준다. 화면을 벗어나 멈췄으면 없다. */
async function run(workshop: Workshop, basis: Basis): Promise<Notice | null> {
  const { instanceId, stage, leaving, showMaking, showTrouble, setRemaking } = workshop;
  const retrying = basis.retry ?? false;
  setRemaking(isRemake(basis));
  showTrouble(null);
  showMaking({ written: 0, retrying });
  for await (const notice of makeVersion({ instanceId, stage }, basis, leaving.current.signal)) {
    if (notice.event !== "progress") return notice;
    showMaking({ written: notice.data.done ?? 0, retrying });
  }
  return null;
}

/** 만들기를 끝낸다. 만들어졌으면 다시 읽고, 아니면 까닭을 보인다. */
async function settle(workshop: Workshop, end: Notice | null): Promise<void> {
  const { readAgain, showMaking, showTrouble } = workshop;
  if (isMade(end)) await readAgain();
  else showTrouble(troubleIn(end));
  showMaking(null);
}

/** 피드백으로 만들며, 대화에는 그 말이 남았는지만 알린다. 나머지는 결과물 자리가 보인다. */
async function* giveFeedback(workshop: Workshop, feedback: string): AsyncGenerator<TalkNotice> {
  const end = await run(workshop, { feedback });
  if (isUnheard(end)) {
    workshop.showMaking(null);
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

/** 다른 창에서 먼저 만들어 거절된 까닭. 첫 버전이 이미 있거나, 남아 있던 피드백이 이미 버전이 됐다. */
const MADE_ELSEWHERE: readonly Failure[] = ["has-versions", "nothing-to-answer"];

/** 만들려던 버전이 있다는 알림인가. 다른 창에서 먼저 만들어 거절된 것도 그렇다. */
function isMade(end: Notice | null): boolean {
  if (end?.event === "refused") return MADE_ELSEWHERE.includes(end.data);
  return end?.event === "done";
}

/** 이 알림에 담긴, 만들지 못한 까닭. 실패를 알리는 것이 아니면 없다. */
function troubleIn(end: Notice | null): MakeTrouble | null {
  if (end?.event === "refused") return { kind: "refused", failure: end.data };
  return end?.event === "failed" ? { kind: "failed", failure: end.data } : null;
}
