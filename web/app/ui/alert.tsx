import type { ReactNode } from "react";
import styles from "./alert.module.css";

/** 무슨 일이 생겼는지(title)와 할 일(children)을 함께 알린다. */
export function Alert({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div role="alert" className={styles.alert}>
      <p className={styles.title}>{title}</p>
      {children}
    </div>
  );
}
