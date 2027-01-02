import type { ReactNode } from "react";
import styles from "../workspace.module.css";

/** TRD 단계의 대화 자리. 대화로 고치는 이슈가 자기 대화로 바꾼다. */
export function TrdTalk(): ReactNode {
  return (
    <p className={styles.notice}>
      결과물 자리에서 PRD 를 분석하면 TRD 3종을 추천합니다. 이 단계의 대화는 아직 쓸 수 없습니다.
    </p>
  );
}
