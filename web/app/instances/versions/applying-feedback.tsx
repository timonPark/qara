import type { ReactNode } from "react";
import { Button } from "../../ui/button";
import { MakeTroubleAlert, type TroubleWords } from "../making/make-trouble-alert";
import { MakingProgress } from "../making/making-progress";
import { useFocusAfterStop } from "../making/use-focus-after-stop";
import type { MakingState } from "./use-making";
import styles from "./versions.module.css";

/** 피드백으로 다시 만드는 방법. 만들지 못했을 때의 글에 쓴다. */
export const RETRY_FEEDBACK = "이 피드백으로 다시 만들기를 눌러 주세요.";

/** 단계에서 피드백으로 만드는 일. */
type FeedbackWork = MakingState & {
  /** 대화가 버전이 되지 못한 피드백으로 끝났는가. */
  readonly endsWithMine: boolean;
};

type ApplyingFeedbackProps = {
  readonly work: FeedbackWork;
  /** 피드백을 반영하는 중이라는 것. */
  readonly doing: string;
  /** 만들지 못했을 때의 글. */
  readonly words: TroubleWords;
};

/** 피드백을 반영하는 진행과, 반영하지 못했을 때의 까닭과 다시 만드는 버튼. 앞 단계의 내용으로 다시 만드는 것은 그 버튼 곁에 보인다. */
export function ApplyingFeedback({ work, doing, words }: ApplyingFeedbackProps): ReactNode {
  const shown = work.remaking ? { ...work, making: null, trouble: null } : work;
  return (
    <>
      <MakingProgress work={shown} doing={doing} />
      {shown.trouble && <MakeTroubleAlert trouble={shown.trouble} words={words} />}
      <RetryFeedback work={work} />
    </>
  );
}

/** 버전이 되지 못한 마지막 피드백이 있으면 다시 만들게 한다. 다시 만드는 동안에도 남겨 초점을 잃지 않게 한다. */
function RetryFeedback({ work }: Pick<ApplyingFeedbackProps, "work">): ReactNode {
  const { making, endsWithMine } = work;
  return endsWithMine && (making === null || making.retrying) ? <RetryButton work={work} /> : null;
}

/** 마지막 피드백으로 다시 만드는 버튼. */
function RetryButton({ work }: Pick<ApplyingFeedbackProps, "work">): ReactNode {
  const { making, remaking, stopAsked, make } = work;
  const button = useFocusAfterStop({ making, stopAsked: stopAsked && !remaking });
  return (
    <div className={styles.retry}>
      <p className={styles.note}>
        마지막으로 보낸 피드백이 아직 버전이 되지 않았습니다. 다시 적지 않아도 만들 수 있습니다.
      </p>
      <Button ref={button} busy={making !== null} onClick={() => void make({ retry: true })}>
        이 피드백으로 다시 만들기
      </Button>
    </div>
  );
}
