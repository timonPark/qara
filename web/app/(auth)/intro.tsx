import type { ReactNode } from "react";
import { STAGE_NAMES } from "../stages";
import styles from "./intro.module.css";

/** qara 가 무엇을 하는 앱인지와 여섯 단계. */
export function Intro(): ReactNode {
  return (
    <section aria-label="qara 소개" className={styles.intro}>
      <p className={styles.name}>qara</p>
      <p className={styles.tagline}>생각을 정리해 개발할 수 있는 문서로 만듭니다.</p>
      <ol className={styles.stages}>
        {Object.values(STAGE_NAMES).map((stage) => (
          <li key={stage}>{stage}</li>
        ))}
      </ol>
    </section>
  );
}
