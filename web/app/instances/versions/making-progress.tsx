import type { ReactNode } from "react";
import type { Making } from "./use-making";
import styles from "./versions.module.css";

type MakingProgressProps = {
  /** 만드는 중이 아니면 없다. */
  readonly making: Making | null;
  /** 만드는 중이라는 것. */
  readonly doing: string;
};

/**
 * 만드는 중이라는 것과 지금까지 받은 글자 수. 전체가 얼마인지는 알 수 없어 퍼센트는 없다.
 * 글자 수는 자주 바뀌므로, 읽어 주는 프로그램이 바뀔 때마다 읽지 않게 따로 둔다.
 */
export function MakingProgress({ making, doing }: MakingProgressProps): ReactNode {
  return (
    <>
      <p role="status" className={styles.note}>
        {making && `${doing} 몇 분 걸릴 수 있습니다. 이 화면을 벗어나면 멈춥니다.`}
      </p>
      {making && (
        <p className={styles.note}>
          지금까지 {making.written.toLocaleString("ko")}자를 받았습니다.
        </p>
      )}
    </>
  );
}
