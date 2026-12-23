"use client";

import { usePathname } from "next/navigation";
import { createContext, type ReactNode, useContext, useEffect, useState } from "react";
import { flushSync } from "react-dom";
import type { Credentials } from "../auth-api";
import { RECOVERY_CODE_PATH } from "../paths";

/** 복구 코드를 받은 까닭. 복구 코드 화면의 글이 달라진다. */
export type CodeReason = "signed-up" | "password-changed";

/** 복구 코드를 보관했다고 표시하면 로그인할 계정과, 그때까지 보여 줄 코드. */
export type PendingLogin = Credentials & {
  readonly recoveryCode: string;
  readonly reason: CodeReason;
};

type PendingLoginHolder = {
  readonly pending: PendingLogin | null;
  readonly setPending: (pending: PendingLogin | null) => void;
};

const PendingLoginContext = createContext<PendingLoginHolder | null>(null);

/** 브라우저가 화면을 얼리기 전에 버린다. 되살렸을 때 코드가 보이지 않게, 화면까지 바로 다시 그린다. */
function forgetWhenFrozen(setPending: PendingLoginHolder["setPending"]): () => void {
  const forget = (): void => flushSync(() => setPending(null));
  window.addEventListener("pagehide", forget);
  return () => window.removeEventListener("pagehide", forget);
}

/** 복구 코드 화면을 떠나면 버리는 상태. 한 번만 보여 주는 코드라서 돌아와도 되살리지 않는다. */
function usePendingLoginState(): PendingLoginHolder {
  const [pending, setPending] = useState<PendingLogin | null>(null);
  const pathname = usePathname();
  const [previousPathname, setPreviousPathname] = useState(pathname);
  if (pathname !== previousPathname) {
    setPreviousPathname(pathname);
    if (pathname !== RECOVERY_CODE_PATH) setPending(null);
  }
  useEffect(() => forgetWhenFrozen(setPending), []);
  return { pending, setPending };
}

/** 복구 코드와 비밀번호를 브라우저 메모리에만 들고 있는다. 저장소나 주소에는 넣지 않는다. */
export function PendingLoginProvider({ children }: { readonly children: ReactNode }): ReactNode {
  return <PendingLoginContext value={usePendingLoginState()}>{children}</PendingLoginContext>;
}

/** 들고 있는 것을 읽거나 바꾼다. */
export function usePendingLogin(): PendingLoginHolder {
  const holder = useContext(PendingLoginContext);
  if (holder === null) throw new Error("PendingLoginProvider 안에서만 쓴다");
  return holder;
}
