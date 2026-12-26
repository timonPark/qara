import type { ReactNode } from "react";
import styles from "./agreements.module.css";

/** 색 말고도 제안과 합의를 가르는 표시. 읽어 주는 프로그램에는 이름으로 알린다. */
export function Mark({ agreed }: { readonly agreed: boolean }): ReactNode {
  return (
    <span role="img" aria-label={agreed ? "합의" : "제안"} className={styles.mark}>
      {agreed ? "✓" : "○"}
    </span>
  );
}
