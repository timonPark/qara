import { useRouter } from "next/navigation";
import { type RefObject, useCallback, useEffect, useRef, useState } from "react";
import { readAgreements } from "../agreements/agreements-api";
import { openStage, type Reading } from "../making/opening";
import type { StageAddress } from "../stage-address";
import { takeFirstMaking } from "./first-making";
import { type MakingState, useMaking } from "./use-making";
import { type ListedVersion, readVersions } from "./versions-api";

/** 프로토타입 단계가 읽는 것. */
type OpenedPrototype = {
  /** 번호 순서다. */
  readonly versions: readonly ListedVersion[];
  /** 문제정의에 버리지 않은 합의가 있는가. */
  readonly hasDefinition: boolean;
};

/** 단계의 버전들과, 그것을 만드는 방법. */
export type StageVersions<Work> = MakingState & {
  readonly reading: Reading<Work>;
  /** 다시 읽은 횟수. 버전이 생기면 대화에도 말이 남으므로, 대화도 이때 다시 읽는다. */
  readonly revision: number;
  /** 대화가 내 말로 끝났는가. 버전이 있으면 그 말은 버전이 되지 못한 피드백이다. */
  readonly endsWithMine: boolean;
  readonly setEndsWithMine: (endsWithMine: boolean) => void;
  /** 버전과 대화를 다시 읽는다. 그릴 때마다 새로 만들지 않는다. */
  readonly readAgain: () => Promise<void>;
};

/** 단계의 결과물을 읽는 방법. 그릴 때마다 새로 만들지 않은 것을 준다. */
export type StageWork<Work> = {
  readonly open: (instanceId: number) => Promise<Reading<Work>>;
  /** 읽은 것에 버전이 하나도 없는가. */
  readonly isUnmade: (work: Work) => boolean;
};

/** 프로토타입의 버전들과, 그것을 만드는 방법. */
export type PrototypeVersions = StageVersions<OpenedPrototype>;

const PROTOTYPE_WORK: StageWork<OpenedPrototype> = {
  open: openPrototype,
  isUnmade: ({ versions }) => versions.length === 0,
};

/** 이 인스턴스의 프로토타입의 버전을 읽고 만든다. */
export function usePrototypeVersions(instanceId: number): PrototypeVersions {
  return useStageVersions({ instanceId, stage: "prototype" }, PROTOTYPE_WORK);
}

/** 이 단계의 버전을 읽고 만든다. 화면을 벗어나도 만들기는 서버에서 이어지고, 다시 열면 이어서 보인다. */
export function useStageVersions<Work>(
  { instanceId, stage }: StageAddress,
  work: StageWork<Work>,
): StageVersions<Work> {
  const { refresh: refreshStages } = useRouter();
  const [reading, setReading] = useState<Reading<Work>>({ kind: "reading" });
  const [revision, setRevision] = useState(0);
  const [endsWithMine, setEndsWithMine] = useState(false);
  const leaving = useRef(new AbortController());
  const readAgain = useCallback(async (): Promise<void> => {
    setReading(await work.open(instanceId));
    setRevision((before) => before + 1);
    // 버전이 생겼으면 마지막 말은 AI 의 말이다. 대화를 다 읽기를 기다리면 그사이 틀린 안내가 보인다.
    setEndsWithMine(false);
    // 버전이 생기면 서버가 단계들의 다시 확인을 표시하거나 지운다.
    refreshStages();
  }, [instanceId, work, refreshStages]);
  const making = useMaking({ instanceId, stage, leaving, readAgain, refreshStages });
  const { make, follow } = making;
  useOpening({ instanceId, stage, work, leavingRef: leaving, show: setReading, make, follow });
  return { reading, revision, endsWithMine, setEndsWithMine, readAgain, ...making };
}

/** 단계를 여는 데 필요한 것. 주소의 값 말고는 그릴 때마다 새로 만들지 않은 것을 준다. */
type Opening<Work> = StageAddress &
  Pick<MakingState, "make" | "follow"> & {
    readonly work: StageWork<Work>;
    /** 화면을 벗어나면 끊긴다. */
    readonly leavingRef: RefObject<AbortController>;
    readonly show: (reading: Reading<Work>) => void;
  };

/** 처음 한 번 읽어 보이고, 만드는 중이면 이어서 보인다. 앞 단계를 확정해 막 넘어왔고 버전이 없으면 만들기를 시작한다. 그 밖에는 저절로 AI 를 부르지 않는다. */
function useOpening<Work>(opening: Opening<Work>): void {
  const { instanceId, stage, work, leavingRef, show, make, follow } = opening;
  const arrived = useRef(false);
  useEffect(() => {
    const controller = new AbortController();
    leavingRef.current = controller;
    // 개발 모드는 화면을 열 때 이 일을 두 번 한다. 첫 번째에 지워진 표시를 두 번째가 잃지 않게 남겨 둔다.
    if (takeFirstMaking({ instanceId, stage })) arrived.current = true;
    void openStage({ instanceId, stage }, work.open, controller.signal).then(({ reading, started }) => {
      if (controller.signal.aborted) return;
      const isMaking = started?.first.event === "progress";
      const starts = arrived.current && !isMaking && reading.kind === "read" && work.isUnmade(reading);
      arrived.current = false;
      show(reading);
      if (starts) void make({ first: true });
      else if (started !== null) void follow(started);
    });
    return () => controller.abort();
  }, [instanceId, stage, work, leavingRef, show, make, follow]);
}

/** 버전과, 만들 수 있는지를 정하는 문제정의의 합의를 함께 읽는다. */
async function openPrototype(instanceId: number): Promise<Reading<OpenedPrototype>> {
  const [versions, definition] = await Promise.all([
    readVersions({ instanceId, stage: "prototype" }),
    readAgreements({ instanceId, stage: "definition" }),
  ]);
  if (!versions.ok) return { kind: "failed", failure: versions.failure };
  if (!definition.ok) return { kind: "failed", failure: definition.failure };
  const hasDefinition = definition.value.some(({ state }) => state === "agreed");
  return { kind: "read", versions: versions.value, hasDefinition };
}
