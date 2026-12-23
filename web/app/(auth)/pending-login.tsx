"use client";

import { usePathname } from "next/navigation";
import { createContext, type ReactNode, useContext, useEffect, useState } from "react";
import { flushSync } from "react-dom";
import type { Credentials } from "../auth-api";

/** 복구 코드를 보관했다고 표시하면 로그인할 계정과, 그때까지 보여 줄 코드. */
export type PendingLogin = Credentials & { recoveryCode: string };

type Value = { pending: PendingLogin | null; setPending: (pending: PendingLogin | null) => void };

const PendingLoginContext = createContext<Value | null>(null);

export const RECOVERY_CODE_PATH = "/recovery-code";

/**
 * 복구 코드와 비밀번호를 브라우저 메모리에만 들고 있다가, 복구 코드 화면을 떠나면 버린다.
 * 한 번만 보여 주는 코드라서 브라우저 저장소나 주소에 넣지 않는다.
 */
export function PendingLoginProvider({ children }: { children: ReactNode }) {
  const [pending, setPending] = useState<PendingLogin | null>(null);

  const pathname = usePathname();
  const [previousPathname, setPreviousPathname] = useState(pathname);
  if (pathname !== previousPathname) {
    setPreviousPathname(pathname);
    if (pathname !== RECOVERY_CODE_PATH) setPending(null);
  }

  // 다른 주소로 떠나면 브라우저가 이 화면을 얼려 두었다가 뒤로 가기에서 되살릴 수 있다.
  useEffect(() => {
    const forget = () => flushSync(() => setPending(null));
    window.addEventListener("pagehide", forget);
    return () => window.removeEventListener("pagehide", forget);
  }, []);

  return <PendingLoginContext value={{ pending, setPending }}>{children}</PendingLoginContext>;
}

export function usePendingLogin(): Value {
  const value = useContext(PendingLoginContext);
  if (value === null) throw new Error("PendingLoginProvider 안에서만 쓴다");
  return value;
}
