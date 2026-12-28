"use client";

import { useRouter } from "next/navigation";
import { createContext, type ReactNode, useContext, useState } from "react";
import type { StageKind } from "../../stages";
import type { Aftermath } from "./aftermath";
import { AftermathAlert } from "./aftermath-alert";
import styles from "./recheck.module.css";

type TellAftermath = (aftermath: Aftermath) => void;

const TellContext = createContext<TellAftermath>(() => {
  throw new Error("작업 화면 밖에서는 달라진 것을 알릴 수 없다");
});

/**
 * 연 단계의 내용을 바꾼 뒤 부른다. 달라진 것이 있으면 작업 화면이 알리고, 단계의 상태를 새로 받는다.
 * 달라진 것이 없으면 앞서 알린 것을 거두기만 한다. 그래서 다시 확인을 지운 쪽은 단계의 상태를 스스로 새로 받고,
 * 확정한 뒤 그 단계에 머무는 쪽은 달라진 것이 없다고 불러 "확정이 풀렸어요"를 거둔다.
 */
export function useTellAftermath(): TellAftermath {
  return useContext(TellContext);
}

type AftermathFrameProps = {
  readonly stage: StageKind;
  /** 연 단계에 다시 확인이 표시돼 있는가. */
  readonly awaitsRecheck: boolean;
  readonly children: ReactNode;
};

/** 단계의 내용을 감싸고, 그 아래에 마지막으로 바꾼 뒤 달라진 것을 알린다. */
export function AftermathFrame({ children, ...opened }: AftermathFrameProps): ReactNode {
  const router = useRouter();
  const [shown, setShown] = useState<Aftermath | null>(null);
  function tell(aftermath: Aftermath): void {
    const differs = aftermath.unconfirmed || aftermath.recheck.length > 0;
    setShown(differs ? aftermath : null);
    if (differs) router.refresh();
  }
  return (
    <TellContext value={tell}>
      {children}
      {shown && (
        <div className={styles.aftermath}>
          <AftermathAlert {...opened} {...shown} />
        </div>
      )}
    </TellContext>
  );
}
