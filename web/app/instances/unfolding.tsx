"use client";

import {
  createContext,
  type ReactNode,
  type RefObject,
  useContext,
  useEffect,
  useRef,
  useState,
} from "react";
import { Button } from "../ui/button";
import styles from "./workspace.module.css";

/** 결과물 자리를 화면 전체에 펼쳤는가와, 그것을 바꾸는 방법. */
type Unfolding = {
  readonly isUnfolded: boolean;
  /** 펼쳤으면 대화로 돌아가고, 아니면 다시 펼친다. */
  readonly toggle: () => void;
};

const UnfoldingContext = createContext<Unfolding | null>(null);

type UnfoldingSlotsProps = {
  /** 펼칠 결과물을 확정한 시각. 확정하지 않았거나 펼치지 않는 단계면 없다. */
  readonly confirmedAt: string | null;
  /** 펼치기 전에도 결과물 자리를 대화 자리보다 넓게 두는가. */
  readonly isWide?: boolean;
  readonly children: ReactNode;
};

/**
 * 대화 자리와 결과물 자리. 결과물을 확정하면 대화 자리를 감추고 결과물 자리를 화면 전체에 펼친다.
 * 대화로 돌아간 것은 그 확정에만 이어진다. 확정이 풀렸다가 다시 확정하면 다시 펼쳐진다.
 * 대화 자리는 지우지 않고 감추기만 해, 적던 말이 남는다.
 */
export function UnfoldingSlots({ confirmedAt, isWide = false, children }: UnfoldingSlotsProps): ReactNode {
  const [talkingSince, setTalkingSince] = useState<string | null>(null);
  const isUnfolded = confirmedAt !== null && confirmedAt !== talkingSince;
  const toggle = (): void => setTalkingSince(isUnfolded ? confirmedAt : null);
  const slots = useTalkInSight(talkingSince);
  const folded = isWide ? `${styles.slots} ${styles.wide}` : styles.slots;
  return (
    <UnfoldingContext value={{ isUnfolded, toggle }}>
      <div ref={slots} className={isUnfolded ? styles.unfolded : folded}>{children}</div>
    </UnfoldingContext>
  );
}

/** 두 자리를 감싼 것에 붙인다. 좁은 화면에서는 대화 자리가 결과물 위에 있어, 대화로 돌아가면 그리로 올라간다. */
function useTalkInSight(talkingSince: string | null): RefObject<HTMLDivElement | null> {
  const slots = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (talkingSince !== null) slots.current?.scrollIntoView({ block: "start" });
  }, [talkingSince]);
  return slots;
}

/** 펼친 화면에서 대화로 돌아가거나 다시 펼치는 버튼. 버튼 하나의 이름만 바뀌어, 눌러도 초점을 잃지 않는다. */
export function UnfoldingButton(): ReactNode {
  const unfolding = useContext(UnfoldingContext);
  if (unfolding === null) throw new Error("작업 화면 밖에서는 결과물을 펼칠 수 없다");
  return (
    <Button onClick={unfolding.toggle}>
      {unfolding.isUnfolded ? "대화로 돌아가기" : "전체 화면으로 보기"}
    </Button>
  );
}
