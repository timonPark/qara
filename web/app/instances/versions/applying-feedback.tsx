import type { ReactNode } from "react";
import { Button } from "../../ui/button";
import { MakeTroubleAlert } from "./make-trouble-alert";
import { MakingProgress } from "./making-progress";
import { usePrototype } from "./prototype-frame";
import { prototypeTroubleWords } from "./prototype-trouble-words";
import styles from "./versions.module.css";

/** 만들지 못했을 때의 글. */
const TROUBLE_WORDS = prototypeTroubleWords(
  "이 피드백으로 다시 만들기를 눌러 주세요.",
  "문제정의 단계에 합의를 하나 이상 남긴 뒤, 여기서 이 피드백으로 다시 만들기를 눌러 주세요.",
);

/** 피드백을 반영하는 진행과, 반영하지 못했을 때의 까닭과 다시 만드는 버튼. */
export function ApplyingFeedback(): ReactNode {
  const { making, trouble } = usePrototype();
  return (
    <>
      <MakingProgress making={making} doing="피드백을 반영해 새 버전을 만드는 중입니다." />
      {trouble && <MakeTroubleAlert trouble={trouble} words={TROUBLE_WORDS} />}
      <RetryFeedback />
    </>
  );
}

/** 버전이 되지 못한 마지막 피드백으로 다시 만드는 버튼. 다시 만드는 동안에도 남겨 초점을 잃지 않게 한다. */
function RetryFeedback(): ReactNode {
  const { making, endsWithMine, make } = usePrototype();
  if (!endsWithMine || (making !== null && !making.retrying)) return null;
  return (
    <div className={styles.retry}>
      <p className={styles.note}>
        마지막으로 보낸 피드백이 아직 버전이 되지 않았습니다. 다시 적지 않아도 만들 수 있습니다.
      </p>
      <Button busy={making !== null} onClick={() => void make({ retry: true })}>
        이 피드백으로 다시 만들기
      </Button>
    </div>
  );
}
