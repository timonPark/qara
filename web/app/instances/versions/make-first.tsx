import { type ReactNode, useId } from "react";
import { Button } from "../../ui/button";
import { MakeTroubleAlert } from "./make-trouble-alert";
import { usePrototype } from "./prototype-frame";
import styles from "./versions.module.css";

/** 지금 만들 수 없는 까닭. 만들 수 있으면 없다. */
function blockedWhy(hasDefinition: boolean, talking: boolean): string | null {
  if (!hasDefinition) return "문제정의 단계에 합의를 하나 이상 남기면 만들 수 있습니다.";
  return talking ? "AI 의 답을 다 받은 뒤에 만들 수 있습니다." : null;
}

/** 첫 버전을 만드는 버튼과, 꺼져 있을 때 할 일. */
export function MakeFirst({ hasDefinition }: { readonly hasDefinition: boolean }): ReactNode {
  const noteId = useId();
  const { written, trouble, make, talking } = usePrototype();
  const why = blockedWhy(hasDefinition, talking);
  const blockedBy = why === null ? undefined : noteId;
  return (
    <div className={styles.make}>
      <Button kind="main" busy={written !== null} blockedBy={blockedBy} onClick={() => void make()}>
        프로토타입 만들기
      </Button>
      <p id={noteId} className={styles.note}>
        {why ?? "문제정의에서 합의한 것으로 눌러 볼 수 있는 화면을 만듭니다."}
      </p>
      <Progress written={written} />
      {trouble && <MakeTroubleAlert trouble={trouble} />}
    </div>
  );
}

/**
 * 만드는 중이라는 것과 지금까지 받은 글자 수. 전체가 얼마인지는 알 수 없어 퍼센트는 없다.
 * 글자 수는 자주 바뀌므로, 읽어 주는 프로그램이 바뀔 때마다 읽지 않게 따로 둔다.
 */
function Progress({ written }: { readonly written: number | null }): ReactNode {
  return (
    <>
      <p role="status" className={styles.note}>
        {written !== null &&
          "프로토타입을 만드는 중입니다. 몇 분 걸릴 수 있습니다. 이 화면을 벗어나면 멈춥니다."}
      </p>
      {written !== null && (
        <p className={styles.note}>지금까지 {written.toLocaleString("ko")}자를 받았습니다.</p>
      )}
    </>
  );
}
