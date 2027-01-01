import { type ReactNode, useId } from "react";
import { Button } from "../../ui/button";
import { MakeTroubleAlert } from "./make-trouble-alert";
import { MakingProgress } from "./making-progress";
import { usePrototype } from "./prototype-frame";
import styles from "./versions.module.css";

/** 지금 만들 수 없는 까닭. 만들 수 있으면 없다. */
function blockedWhy(hasDefinition: boolean, talking: boolean): string | null {
  if (!hasDefinition) return "문제정의 단계에 합의를 하나 이상 남기면 만들 수 있습니다.";
  return talking ? "AI 의 답을 다 받은 뒤에 만들 수 있습니다." : null;
}

/** 만들지 못했을 때 할 일. 켜진 버튼이 거절됐으면 이 화면이 옛것이다. */
const TROUBLE_TODOS = {
  retry: "프로토타입 만들기를 다시 눌러 주세요.",
  whenNotReady: "다른 창에서 바뀐 내용이 있습니다. 화면을 새로 고쳐 주세요.",
};

/** 첫 버전을 만드는 버튼과, 꺼져 있을 때 할 일. */
export function MakeFirst({ hasDefinition }: { readonly hasDefinition: boolean }): ReactNode {
  const noteId = useId();
  const { making, trouble, make, talking } = usePrototype();
  const why = blockedWhy(hasDefinition, talking);
  const blockedBy = why === null ? undefined : noteId;
  return (
    <div className={styles.make}>
      <Button kind="main" busy={making !== null} blockedBy={blockedBy} onClick={() => void make({})}>
        프로토타입 만들기
      </Button>
      <p id={noteId} className={styles.note}>
        {why ?? "문제정의에서 합의한 것으로 눌러 볼 수 있는 화면을 만듭니다."}
      </p>
      <MakingProgress doing="프로토타입을 만드는 중입니다." />
      {trouble && <MakeTroubleAlert trouble={trouble} {...TROUBLE_TODOS} />}
    </div>
  );
}
