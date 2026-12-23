import type { MouseEvent, ReactNode } from "react";
import styles from "./button.module.css";

type SubmitButtonProps = {
  /** 보내는 중인가. 그동안 버튼은 눌리지 않는 모양이 된다. */
  readonly busy: boolean;
  readonly busyLabel: string;
  /** 대표 버튼은 한 화면에 하나만 둔다. */
  readonly kind?: "main" | "plain";
  readonly children: ReactNode;
};

/** 폼을 보내는 버튼. 초점을 잃지 않도록 disabled 대신 aria-disabled 를 쓴다. */
export function SubmitButton({
  busy,
  busyLabel,
  kind = "main",
  children,
}: SubmitButtonProps): ReactNode {
  return (
    <button type="submit" className={styles[kind]} aria-disabled={busy}>
      {busy ? busyLabel : children}
    </button>
  );
}

type ButtonProps = {
  readonly onClick: (event: MouseEvent<HTMLButtonElement>) => void;
  /** 일하는 중인가. 그동안은 눌러도 다시 하지 않는다. */
  readonly busy?: boolean;
  readonly children: ReactNode;
};

/** 화면 안에서 일을 하는 보통 버튼. */
export function Button({
  onClick,
  busy = false,
  children,
}: ButtonProps): ReactNode {
  return (
    <button
      type="button"
      className={styles.plain}
      aria-disabled={busy}
      onClick={busy ? undefined : onClick}
    >
      {children}
    </button>
  );
}
