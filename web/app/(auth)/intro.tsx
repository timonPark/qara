import type { ReactNode } from "react";
import styles from "./intro.module.css";

const STAGES = ["문제인식", "문제정의", "프로토타입", "PRD", "TRD", "디자인"] as const;

/** qara 가 무엇을 하는 앱인지와 여섯 단계. */
export function Intro(): ReactNode {
  return (
    <section aria-label="qara 소개" className={styles.intro}>
      <p className={styles.name}>qara</p>
      <p className={styles.tagline}>생각을 정리해 개발할 수 있는 문서로 만듭니다.</p>
      <ol className={styles.stages}>
        {STAGES.map((stage) => (
          <li key={stage}>{stage}</li>
        ))}
      </ol>
    </section>
  );
}
