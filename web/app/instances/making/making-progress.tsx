import { type ReactNode, useState } from "react";
import type { Failure } from "../../failure";
import { Button } from "../../ui/button";
import { FailureAlert } from "../../ui/failure-alert";
import styles from "./making.module.css";
import type { OngoingState } from "./use-ongoing";

type MakingProgressProps = {
  readonly work: Pick<OngoingState, "stop"> & {
    /** 만드는 중이 아니면 없다. `written` 은 지금까지 받은 글자 수이고, 세지 않으면 없다. */
    readonly making: { readonly written?: number } | null;
  };
  /** 만드는 중이라는 것. */
  readonly doing: string;
};

/**
 * 만드는 중이라는 것, 지금까지 받은 글자 수, 멈추는 버튼. 전체가 얼마인지는 알 수 없어 퍼센트는 없다.
 * 글자 수는 자주 바뀌므로, 읽어 주는 프로그램이 바뀔 때마다 읽지 않게 따로 둔다.
 */
export function MakingProgress({ work, doing }: MakingProgressProps): ReactNode {
  const { making, stop } = work;
  return (
    <>
      <p role="status" className={styles.note}>
        {making && `${doing} 몇 분 걸릴 수 있습니다. 다른 화면을 봐도 계속 만듭니다.`}
      </p>
      {making && (
        <div className={styles.making}>
          {making.written !== undefined && (
            <p className={styles.note}>지금까지 {making.written.toLocaleString("ko")}자를 받았습니다.</p>
          )}
          <StopMaking stop={stop} />
        </div>
      )}
    </>
  );
}

/** 만들기를 멈추는 버튼과, 멈추지 못한 까닭. 멈추면 만드는 중이라는 것과 함께 사라진다. */
function StopMaking({ stop }: Pick<OngoingState, "stop">): ReactNode {
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState<Failure | null>(null);
  async function press(): Promise<void> {
    setBusy(true);
    setFailure(null);
    setFailure(await stop());
    setBusy(false);
  }
  return (
    <>
      <Button busy={busy} onClick={() => void press()}>
        멈추기
      </Button>
      {failure && <FailureAlert failure={failure} title="만들기를 멈추지 못했어요" retry="멈추기를 다시 눌러 주세요." />}
    </>
  );
}
