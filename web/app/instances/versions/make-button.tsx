import { type ReactNode, useId } from "react";
import { Button } from "../../ui/button";
import { MakeTroubleAlert, type TroubleWords } from "./make-trouble-alert";
import type { Making } from "./use-versions";
import styles from "./versions.module.css";

/** 결과물마다 다른 글. */
export type MakeWords = TroubleWords & {
  /** 무엇으로 무엇을 만드는가. */
  readonly intro: string;
  /** 만드는 중이라는 것. */
  readonly doing: string;
};

type MakeButtonProps = {
  readonly making: Making;
  readonly words: MakeWords;
  /** 지금 만들 수 없는 까닭. 만들 수 있으면 없다. */
  readonly why: string | null;
};

/** 첫 버전을 만드는 버튼과, 꺼져 있을 때 할 일, 만드는 동안의 진행, 만들지 못한 까닭. */
export function MakeButton({ making, words, why }: MakeButtonProps): ReactNode {
  const noteId = useId();
  const { written, trouble, make } = making;
  const blockedBy = why === null ? undefined : noteId;
  return (
    <div className={styles.make}>
      <Button kind="main" busy={written !== null} blockedBy={blockedBy} onClick={() => void make()}>
        {words.button}
      </Button>
      <p id={noteId} className={styles.note}>
        {why ?? words.intro}
      </p>
      <Progress written={written} doing={words.doing} />
      {trouble && <MakeTroubleAlert trouble={trouble} words={words} />}
    </div>
  );
}

type ProgressProps = Pick<Making, "written"> & Pick<MakeWords, "doing">;

/**
 * 만드는 중이라는 것과 지금까지 받은 글자 수. 전체가 얼마인지는 알 수 없어 퍼센트는 없다.
 * 글자 수는 자주 바뀌므로, 읽어 주는 프로그램이 바뀔 때마다 읽지 않게 따로 둔다.
 */
function Progress({ written, doing }: ProgressProps): ReactNode {
  return (
    <>
      <p role="status" className={styles.note}>
        {written !== null && `${doing} 몇 분 걸릴 수 있습니다. 이 화면을 벗어나면 멈춥니다.`}
      </p>
      {written !== null && (
        <p className={styles.note}>지금까지 {written.toLocaleString("ko")}자를 받았습니다.</p>
      )}
    </>
  );
}
