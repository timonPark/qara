import { type ReactNode, useId } from "react";
import { Button } from "../../ui/button";
import { MakeTroubleAlert, type TroubleWords } from "../making/make-trouble-alert";
import { MakingProgress } from "../making/making-progress";
import { useFocusAfterStop } from "../making/use-focus-after-stop";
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
  const blockedBy = why === null ? undefined : noteId;
  const button = useFocusAfterStop(work);
  const make = (): void => void work.make({ first: true });
  return (
    <div className={styles.make}>
      <Button ref={button} kind="main" busy={work.making !== null} blockedBy={blockedBy} onClick={make}>
        {words.button}
      </Button>
      <MakingNotes {...{ noteId, work, words, why }} />
    </div>
  );
}

/** 버전이 있는데 앞 단계의 내용으로 다시 만드는 버튼. 대표 버튼은 확정하는 버튼이라 글자만 둔다. */
export function RemakeButton({ work, words, why }: MakeButtonProps): ReactNode {
  const noteId = useId();
  const blockedBy = why === null ? undefined : noteId;
  // 피드백을 반영하는 진행과 까닭은 다른 자리에 보인다.
  const shown = work.remaking ? work : { ...work, making: null, trouble: null, stopAsked: false };
  const button = useFocusAfterStop(shown);
  return (
    <div className={styles.remake}>
      <Button ref={button} busy={work.making !== null} blockedBy={blockedBy} onClick={() => void work.make({})}>
        {words.button}
      </Button>
      <MakingNotes {...{ noteId, words, why }} work={shown} />
    </div>
  );
}

type MakingNotesProps = Omit<MakeButtonProps, "work"> & {
  /** 버튼을 설명하는 글의 id. */
  readonly noteId: string;
  readonly work: Pick<MakingState, "making" | "trouble" | "stop">;
};

/** 만드는 버튼 아래의 글. 무엇을 만드는지나 꺼진 까닭, 진행, 만들지 못한 까닭이다. */
function MakingNotes({ noteId, work, words, why }: MakingNotesProps): ReactNode {
  const { trouble } = work;
  return (
    <>
      <p id={noteId} className={styles.note}>
        {why ?? words.intro}
      </p>
      <MakingProgress work={work} doing={words.doing} />
      {trouble && <MakeTroubleAlert trouble={trouble} words={words} />}
    </>
  );
}
