import { type ReactNode, useEffect, useRef } from "react";
import styles from "./auth.module.css";

/** 화면이 바뀐 것을 화면 낭독기도 알 수 있게, 나타날 때 초점을 받는 제목. */
export function FocusedTitle({ children }: { readonly children: string }): ReactNode {
  const title = useRef<HTMLHeadingElement>(null);
  useEffect(() => title.current?.focus(), []);
  return (
    <h1 ref={title} tabIndex={-1} className={styles.title}>
      {children}
    </h1>
  );
}
