import { type RefObject, useLayoutEffect, useRef } from "react";
import type { Talk } from "./talk";

/** 끝에서 이만큼 안이면 끝을 보고 있는 것으로 친다. */
const NEAR_END_PX = 40;

type FollowedLog = {
  readonly ref: RefObject<HTMLDivElement | null>;
  readonly onScroll: () => void;
};

/** 대화 자리를 마지막으로 본 때의 모습. */
type Seen = {
  readonly top: number;
  readonly height: number;
  /** 새 말을 따라 내려가는 중인가. */
  readonly following: boolean;
};

/**
 * 새 말이 오면 끝을 보여 준다. 위로 올려 읽는 중이면 따라 내려가지 않고, 내가 말하면 다시 끝으로 간다.
 * 스크롤 알림은 위치가 바뀐 다음 프레임에 온다. 그 전에 말이 바뀔 수 있어, 알림만 믿지 않고 위치를 마지막으로 본 것과 견준다.
 * 말이 바뀌고 따라가기 전에 알림이 끼어들면 길어진 만큼 끝에서 먼 것으로 보인다. 그 틈이 없게 useLayoutEffect 를 쓴다.
 */
export function useFollowEnd({ lines, answering }: Pick<Talk, "lines" | "answering">): FollowedLog {
  const log = useRef<HTMLDivElement>(null);
  const seen = useRef<Seen>({ top: 0, height: 0, following: true });
  useLayoutEffect(() => {
    if (log.current !== null && lines.at(-1)?.speaker === "person") {
      seen.current = look(log.current, true);
    }
  }, [lines]);
  useLayoutEffect(() => {
    if (log.current !== null) seen.current = follow(log.current, seen.current);
  }, [lines, answering]);
  useFollowWhenShown(log, seen);
  function onScroll(): void {
    const box = log.current;
    if (box !== null) seen.current = look(box, isNearEnd(box, box.scrollHeight));
  }
  return { ref: log, onScroll };
}

/** 감춰진 동안에는 길이가 없어 끝으로 내릴 수 없다. 감췄던 대화 자리가 다시 보이면, 따라가는 중이었을 때 끝을 보여 준다. */
function useFollowWhenShown(log: RefObject<HTMLDivElement | null>, seen: RefObject<Seen>): void {
  useLayoutEffect(() => {
    const box = log.current;
    if (box === null) return;
    const wasHidden = { current: box.clientHeight === 0 };
    const observer = new ResizeObserver(() => {
      const isHidden = box.clientHeight === 0;
      if (wasHidden.current && !isHidden) {
        seen.current = follow(box, { ...seen.current, top: box.scrollTop });
      }
      wasHidden.current = isHidden;
    });
    observer.observe(box);
    return () => observer.disconnect();
  }, [log, seen]);
}

/** 대화 자리의 지금 모습. */
function look({ scrollTop, scrollHeight }: HTMLDivElement, following: boolean): Seen {
  return { top: scrollTop, height: scrollHeight, following };
}

/** 대화의 길이가 이만큼일 때 끝을 보고 있는가. */
function isNearEnd({ scrollTop, clientHeight }: HTMLDivElement, height: number): boolean {
  return height - scrollTop - clientHeight < NEAR_END_PX;
}

/** 말이 바뀐 뒤, 따라가는 중이면 끝으로 내린다. 알림 없이 위치가 바뀌었으면 말이 바뀌기 전이나 지금의 끝을 보고 있을 때만 따라간다. */
function follow(box: HTMLDivElement, { top, height, following }: Seen): Seen {
  const moved = box.scrollTop !== top;
  const follows = moved ? isNearEnd(box, height) || isNearEnd(box, box.scrollHeight) : following;
  if (follows) box.scrollTop = box.scrollHeight;
  return look(box, follows);
}
