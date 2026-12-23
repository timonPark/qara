import { useCallback, useEffect, useRef, useState } from "react";
import type { Failure } from "../../failure";
import type { Result } from "../../send-json";
import { readCliStatus } from "./ai-api";
import type { CheckState } from "./use-check";
import type { CliStatus, Provider } from "./settings";

/** CLI 의 상태를 어디까지 아는가. */
export type CliState =
  | { readonly kind: "reading" }
  | { readonly kind: "known"; readonly status: CliStatus }
  | { readonly kind: "failed"; readonly failure: Failure };

type CliWatch = {
  readonly state: CliState;
  /** 다시 알아본다. */
  readonly reread: () => void;
  /** 연결 확인에서 안 것에 맞춘다. 위아래가 서로 다른 말을 하지 않게 한다. */
  readonly follow: (check: CheckState) => void;
};

/** 이 AI 의 구독 연결이 쓰는 CLI 의 상태. 쓸 때만 알아본다. AI 에는 요청이 나가지 않는다. */
export function useCliStatus(provider: Provider, used: boolean): CliWatch {
  const { state, show, read } = useReading(provider);
  useEffect(() => {
    if (used) void read();
  }, [used, read]);
  function reread(): void {
    show({ kind: "reading" });
    void read();
  }
  function follow(check: CheckState): void {
    if (!used) return;
    const status = statusFrom(check);
    if (status !== null) show({ kind: "known", status });
    else if (check.kind === "connected") void read();
  }
  return { state, reread, follow };
}

type Reading = {
  readonly state: CliState;
  /** 이 상태를 보인다. 아직 오지 않은 답은 버린다. */
  readonly show: (state: CliState) => void;
  readonly read: () => Promise<void>;
};

/** 상태를 읽는다. 늦게 온 앞의 답이 새 상태를 덮어쓰지 않게, 마지막으로 물은 것의 답만 받는다. */
function useReading(provider: Provider): Reading {
  const [state, setState] = useState<CliState>({ kind: "reading" });
  const latest = useRef(0);
  const show = useCallback((next: CliState): void => {
    latest.current += 1;
    setState(next);
  }, []);
  const read = useCallback(async (): Promise<void> => {
    const asked = ++latest.current;
    const result = await readCliStatus(provider);
    if (asked === latest.current) setState(stateFrom(result));
  }, [provider]);
  return { state, show, read };
}

/** 읽은 답을 보일 상태로 바꾼다. */
function stateFrom(result: Result<CliStatus>): CliState {
  if (result.ok) return { kind: "known", status: result.value };
  return { kind: "failed", failure: result.failure };
}

/** 연결 확인의 실패가 알려 주는 상태. 저장된 로그인이 만료된 것은 부를 때만 드러난다. */
function statusFrom(check: CheckState): CliStatus | null {
  if (check.kind !== "failed") return null;
  switch (check.failure.detail) {
    case "cli_missing":
      return { installed: false, logged_in: null };
    case "cli_logged_out":
      return { installed: true, logged_in: false };
    default:
      return null;
  }
}
