import type { ReactNode } from "react";
import styles from "./workspace.module.css";

/** 아직 만들지 않은 단계의 대화 자리. 그 단계를 만드는 이슈가 자기 대화로 바꾼다. */
export function NotOpenYet(): ReactNode {
  return (
    <p className={styles.notice}>
      아직 쓸 수 없는 단계입니다. 지금은 문제인식, 문제정의, 프로토타입에서 AI 와 대화할 수 있습니다.
    </p>
  );
}
