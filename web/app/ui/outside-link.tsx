import type { ReactNode } from "react";
import styles from "./button.module.css";

type OutsideLinkProps = { readonly href: string; readonly children: ReactNode };

/** qara 밖의 문서를 새 창으로 여는, 보통 버튼 모양의 링크. */
export function OutsideLink({ href, children }: OutsideLinkProps): ReactNode {
  return (
    <a href={href} target="_blank" rel="noreferrer" className={styles.plain}>
      {children}
    </a>
  );
}
