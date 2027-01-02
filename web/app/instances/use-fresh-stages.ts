import { useRouter } from "next/navigation";
import { useEffect } from "react";
import { peekJson } from "../send-json";
import type { OpenedInstance, StageStatus } from "./instances";

/** 만드는 동안 단계의 상태를 다시 읽는 간격. 끝나고 5초 안에 화면이 바뀌어야 한다. */
const REREAD_AFTER_MS = 2_000;

/**
 * 만드는 중인 단계가 있는 동안 단계의 상태를 되풀이해 읽고, 보이는 것과 달라졌으면 화면을 새로 받는다.
 * 만드는 중인 단계가 없으면 묻지 않는다.
 */
export function useFreshStages(instanceId: number, stages: readonly StageStatus[]): void {
  const { refresh } = useRouter();
  const isMaking = stages.some(({ making }) => making);
  const shown = JSON.stringify(stages);
  useEffect(() => {
    if (!isMaking) return;
    const leaving = new AbortController();
    void rereadStages({ instanceId, shown, refresh, signal: leaving.signal });
    return () => leaving.abort();
  }, [instanceId, isMaking, shown, refresh]);
}

type Rereading = {
  readonly instanceId: number;
  /** 지금 보이는 단계들을 글로 적은 것. */
  readonly shown: string;
  readonly refresh: () => void;
  /** 화면을 벗어나거나 보이는 것이 바뀌면 끊긴다. */
  readonly signal: AbortSignal;
};

/**
 * 끊길 때까지 단계의 상태를 읽는다. 읽지 못하면 보이는 것을 그대로 두고 다시 읽는다.
 * 읽지 못할 때 화면을 새로 받으면 작업 화면이 알림으로 바뀌어 적던 말이 사라지므로, 읽은 것을 보고 나서만 받는다.
 */
async function rereadStages({ instanceId, shown, refresh, signal }: Rereading): Promise<void> {
  while (!signal.aborted) {
    await new Promise((resolve) => setTimeout(resolve, REREAD_AFTER_MS));
    if (signal.aborted) return;
    const read = await peekJson<OpenedInstance>(`/api/instances/${instanceId}`, signal);
    if (signal.aborted) return;
    if (read.ok && JSON.stringify(read.value.stages) !== shown) refresh();
  }
}
