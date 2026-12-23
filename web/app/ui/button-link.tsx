import Link from "next/link";
import type { ReactNode } from "react";
import styles from "./button.module.css";

type ButtonLinkProps = { readonly href: string; readonly children: ReactNode };

/** 다른 화면으로 가는, 보통 버튼 모양의 링크. */
export function ButtonLink({ href, children }: ButtonLinkProps): ReactNode {
  return (
    <Link href={href} className={styles.plain}>
      {children}
    </Link>
  );
}
