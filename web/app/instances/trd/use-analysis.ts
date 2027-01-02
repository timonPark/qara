import { useRouter } from "next/navigation";
import { type RefObject, useCallback, useEffect, useRef, useState } from "react";
import type { Notice } from "../../notices";
import { openStage, type Reading } from "../making/opening";
import { type OngoingState, settleStarted, useOngoing, watchStarted, type Workshop } from "../making/use-ongoing";
import { type Answers, type OpenedTrd, readTrd, startAnalysis } from "./trd-api";

/** TRD 단계의 분석과, 그것을 시작하고 멈추는 방법. */
export type AnalysisWork = Pick<OngoingState, "ongoing" | "trouble" | "stopAsked" | "stop"> & {
  readonly reading: Reading<OpenedTrd>;
  /** 다시 읽은 횟수. 이 화면에서 분석이 끝나면 늘어난다. */
  readonly revision: number;
  /** 이 답들로 분석하고, 끝난 까닭을 돌려준다. 화면을 벗어났으면 없다. */
  readonly analyze: (answers: Answers) => Promise<Notice | null>;
};

/** 이 인스턴스의 분석을 읽고 시작한다. 화면을 벗어나도 분석은 서버에서 이어지고, 다시 열면 이어서 보인다. */
export function useAnalysis(instanceId: number): AnalysisWork {
  const { refresh: refreshStages } = useRouter();
  const [reading, setReading] = useState<Reading<OpenedTrd>>({ kind: "reading" });
  const [revision, setRevision] = useState(0);
  const leaving = useRef(new AbortController());
  const readAgain = useCallback(async (): Promise<void> => {
    setReading(await openTrd(instanceId));
    setRevision((before) => before + 1);
    // 분석이 끝나면 서버가 이 단계의 다시 확인을 지울 수 있다.
    refreshStages();
  }, [instanceId, refreshStages]);
  const place = { instanceId, stage: "trd", leaving, readAgain, refreshStages } as const;
  const { workshop, follow, ...ongoing } = useOngoing(place);
  useOpening({ instanceId, leavingRef: leaving, show: setReading, follow });
  return { ...ongoing, reading, revision, analyze: (answers) => analyze(workshop, answers) };
}

/** 단계를 여는 데 필요한 것. 번호 말고는 그릴 때마다 새로 만들지 않은 것을 준다. */
type Opening = Pick<OngoingState, "follow"> & {
  readonly instanceId: number;
  /** 화면을 벗어나면 끊긴다. */
  readonly leavingRef: RefObject<AbortController>;
  readonly show: (reading: Reading<OpenedTrd>) => void;
};

/** 처음 한 번 읽어 보이고, 분석하는 중이면 이어서 보인다. 저절로 분석을 시작하지 않는다. */
function useOpening({ instanceId, leavingRef, show, follow }: Opening): void {
  useEffect(() => {
    const controller = new AbortController();
    leavingRef.current = controller;
    const address = { instanceId, stage: "trd" } as const;
    void openStage(address, openTrd, controller.signal).then(({ reading, started }) => {
      if (controller.signal.aborted) return;
      show(reading);
      if (started !== null) void follow(started);
    });
    return () => controller.abort();
  }, [instanceId, leavingRef, show, follow]);
}

/** 지금의 분석을 읽는다. */
async function openTrd(instanceId: number): Promise<Reading<OpenedTrd>> {
  const opened = await readTrd(instanceId);
  return opened.ok ? { kind: "read", ...opened.value } : { kind: "failed", failure: opened.failure };
}

/** 분석을 시작해 끝까지 보인다. 다른 창에서 이미 분석하는 중이면 그것을 이어서 보인다. */
async function analyze(workshop: Workshop, answers: Answers): Promise<Notice | null> {
  const notices = startAnalysis(workshop.instanceId, answers, workshop.leaving.current.signal);
  const end = await watchStarted(workshop, notices, "analysis");
  await settleStarted(workshop, end);
  return end;
}
