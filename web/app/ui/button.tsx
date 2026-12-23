import Link from "next/link";
import type { ReactNode } from "react";
import styles from "./button.module.css";

/** main(대표)은 한 화면에 하나만 둔다. plain 은 보통, sub 는 보조 버튼이다. */
type Kind = "main" | "plain" | "sub";

type ButtonLinkProps = {
  readonly href: string;
  readonly kind: Kind;
  readonly children: ReactNode;
};

/** 다른 화면으로 가는 버튼. */
export function ButtonLink({ href, kind, children }: ButtonLinkProps): ReactNode {
  return (
    <Link href={href} className={styles[kind]}>
      {children}
    </Link>
  );
}

type SubmitButtonProps = {
  /** 보내는 중인가. 그동안 버튼은 눌리지 않는 모양이 된다. */
  readonly busy: boolean;
  readonly busyLabel: string;
  readonly children: ReactNode;
};

/** 폼을 보내는 대표 버튼. 초점을 잃지 않도록 disabled 대신 aria-disabled 를 쓴다. */
export function SubmitButton({ busy, busyLabel, children }: SubmitButtonProps): ReactNode {
  return (
    <button type="submit" className={styles.main} aria-disabled={busy}>
      {busy ? busyLabel : children}
    </button>
  );
}

type ButtonProps = { readonly onClick: () => void; readonly children: ReactNode };

/** 화면 안에서 일을 하는 보통 버튼. */
export function Button({ onClick, children }: ButtonProps): ReactNode {
  return (
    <button type="button" className={styles.plain} onClick={onClick}>
      {children}
    </button>
  );
}
