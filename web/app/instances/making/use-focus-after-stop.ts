import { type RefObject, useEffect, useRef } from "react";

/** 멈출 수 있는 만들기의 모습. */
type Stoppable = {
  /** 만드는 중이 아니면 없다. */
  readonly making: object | null;
  /** 마지막 만들기를 이 화면에서 멈추라고 했는가. */
  readonly stopAsked: boolean;
};

/**
 * 다시 만드는 버튼에 붙인다. 만들기를 멈춰 "멈추기" 버튼이 사라지며 초점을 잃었으면 여기에 준다.
 * 그사이 다른 곳을 쓰고 있으면 초점을 빼앗지 않는다.
 */
export function useFocusAfterStop(
  { making, stopAsked }: Stoppable,
): RefObject<HTMLButtonElement | null> {
  const button = useRef<HTMLButtonElement>(null);
  const isStopped = stopAsked && making === null;
  useEffect(() => {
    if (isStopped && document.activeElement === document.body) button.current?.focus();
  }, [isStopped]);
  return button;
}
