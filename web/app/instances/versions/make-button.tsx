import { type ReactNode, useId } from "react";
import { Button } from "../../ui/button";
import { MakeTroubleAlert, type TroubleWords } from "./make-trouble-alert";
import { MakingProgress } from "./making-progress";
import type { MakingState } from "./use-making";
import styles from "./versions.module.css";

/** 결과물마다 다른 글. */
export type MakeWords = TroubleWords & {
  /** 만드는 버튼의 이름. */
  readonly button: string;
  /** 무엇으로 무엇을 만드는가. */
  readonly intro: string;
  /** 만드는 중이라는 것. */
  readonly doing: string;
};

type MakeButtonProps = {
  readonly work: MakingState;
  readonly words: MakeWords;
  /** 지금 만들 수 없는 까닭. 만들 수 있으면 없다. */
  readonly why: string | null;
};

/** 첫 버전을 만드는 버튼과, 꺼져 있을 때 할 일, 만드는 동안의 진행, 만들지 못한 까닭. */
export function MakeButton({ work, words, why }: MakeButtonProps): ReactNode {
  const noteId = useId();
  const { making, trouble, make } = work;
  const blockedBy = why === null ? undefined : noteId;
  return (
    <div className={styles.make}>
      <Button kind="main" busy={making !== null} blockedBy={blockedBy} onClick={() => void make({})}>
        {words.button}
      </Button>
      <p id={noteId} className={styles.note}>
        {why ?? words.intro}
      </p>
      <MakingProgress making={making} doing={words.doing} />
      {trouble && <MakeTroubleAlert trouble={trouble} words={words} />}
    </div>
  );
}
