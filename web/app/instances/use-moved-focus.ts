import { type RefObject, useEffect, useRef } from "react";
import type { StageKind } from "../stages";

/** 단계 막대를 누르거나 확정해서 옮겨 가는 중인 단계. 화면이 새로 그려져도 남도록 부품 밖에 둔다. */
let movingTo: StageKind | null = null;

/** 이 단계로 옮겨 간다고 적어 둔다. 화면이 바뀌면 단계 막대의 그 링크가 초점을 받는다. */
export function moveFocusTo(kind: StageKind): void {
  movingTo = kind;
}

/**
 * 연 단계의 링크에 붙인다. 단계를 옮기면 화면이 새로 그려져 누른 링크나 버튼의 초점이 사라지므로, 연 단계의 링크에 준다.
 * 키보드로 옮겨 다니는 사람이 처음부터 다시 오지 않게 한다. 주소로 바로 연 화면에서는 초점을 옮기지 않는다.
 */
export function useMovedFocus(opened: StageKind): RefObject<HTMLAnchorElement | null> {
  const link = useRef<HTMLAnchorElement>(null);
  useEffect(() => {
    if (movingTo === opened) link.current?.focus();
    movingTo = null;
  }, [opened]);
  return link;
}
