import Link from "next/link";
import type { ComponentProps } from "react";
import styles from "./button.module.css";

/** main(대표)은 한 화면에 하나만 둔다. plain 은 보통, sub 는 보조 버튼이다. */
type Kind = "main" | "plain" | "sub";

const classes = { main: `${styles.button} ${styles.main}`, plain: styles.button, sub: `${styles.button} ${styles.sub}` };

export function Button({
  kind = "plain",
  type = "button",
  ...props
}: Omit<ComponentProps<"button">, "className"> & { kind?: Kind }) {
  return <button {...props} type={type} className={classes[kind]} />;
}

/** 다른 화면으로 가는 버튼. */
export function ButtonLink({
  kind = "plain",
  ...props
}: Omit<ComponentProps<typeof Link>, "className"> & { kind?: Kind }) {
  return <Link {...props} className={classes[kind]} />;
}
