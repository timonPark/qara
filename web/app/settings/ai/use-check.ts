import { useEffect, useRef, useState } from "react";
import type { Failure } from "../../failure";
import { type Notice, readNotices, type TaskFailure } from "../../notices";
import { openFresh } from "../../open-fresh";
import { LOGIN_PATH } from "../../paths";

/** 연결 확인이 어디까지 갔는가. */
export type CheckState =
  | { readonly kind: "idle" | "unsaved" | "checking" | "connected" }
  | { readonly kind: "failed"; readonly failure: TaskFailure }
  | { readonly kind: "refused"; readonly failure: Failure };

type Check = { readonly state: CheckState; readonly check: () => Promise<void> };

/** 저장된 연결로 AI 를 한 번 불러 보고, 새로 안 것을 `onNews` 에도 알린다. 화면을 벗어나면 멈춘다. */
export function useCheck(isUnsaved: () => boolean, onNews: (state: CheckState) => void): Check {
  const [state, setState] = useState<CheckState>({ kind: "idle" });
  const running = useRef<AbortController | null>(null);
  useEffect(() => () => running.current?.abort(), []);
  async function check(): Promise<void> {
    if (isUnsaved()) return setState({ kind: "unsaved" });
    const controller = new AbortController();
    running.current = controller;
    setState({ kind: "checking" });
    for await (const notice of readNotices("/api/ai/check", {}, controller.signal)) {
      const next = stateAfter(notice);
      setState(next);
      onNews(next);
    }
  }
  return { state, check };
}

/** 이 알림을 받은 뒤의 상태. 그사이 로그아웃됐으면 로그인 화면을 연다. */
function stateAfter(notice: Notice): CheckState {
  switch (notice.event) {
    case "done":
      return { kind: "connected" };
    case "failed":
      return { kind: "failed", failure: notice.data };
    case "refused":
      if (notice.data === "not-logged-in") openFresh(LOGIN_PATH);
      return { kind: "refused", failure: notice.data };
    default:
      return { kind: "checking" };
  }
}
