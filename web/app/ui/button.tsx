import type { MouseEvent, ReactNode, Ref } from "react";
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
  /** 아직 누를 수 없는 까닭이 적힌 요소의 id. 있으면 버튼이 꺼진다. */
  readonly blockedBy?: string;
  /** 대표 버튼은 한 화면에 하나만 둔다. */
  readonly kind?: "main" | "plain";
  /** 화면이 바뀌며 나타날 때 초점을 받는다. */
  readonly autoFocus?: boolean;
  readonly ref?: Ref<HTMLButtonElement>;
  readonly children: ReactNode;
};

/** 화면 안에서 일을 하는 버튼. 꺼져 있어도 초점은 받아, 까닭을 읽을 수 있다. */
export function Button({ ref, children, ...props }: ButtonProps): ReactNode {
  const { onClick, busy = false, blockedBy, kind = "plain", autoFocus = false } = props;
  const off = busy || blockedBy !== undefined;
  return (
    <button
      ref={ref}
      type="button"
      className={styles[kind]}
      autoFocus={autoFocus}
      aria-disabled={off}
      aria-describedby={blockedBy}
      onClick={off ? undefined : onClick}
    >
      {children}
    </button>
  );
}
