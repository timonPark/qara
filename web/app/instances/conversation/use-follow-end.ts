import { type RefObject, useEffect, useRef } from "react";
import type { Talk } from "./talk";

/** 끝에서 이만큼 안이면 끝을 보고 있는 것으로 친다. */
const NEAR_END_PX = 40;

type FollowedLog = {
  readonly ref: RefObject<HTMLDivElement | null>;
  readonly onScroll: () => void;
};

/** 새 말이 오면 끝을 보여 준다. 위로 올려 읽는 중이면 따라 내려가지 않고, 내가 말하면 다시 끝으로 간다. */
export function useFollowEnd({ lines, answering }: Pick<Talk, "lines" | "answering">): FollowedLog {
  const log = useRef<HTMLDivElement>(null);
  const following = useRef(true);
  useEffect(() => {
    if (lines.at(-1)?.speaker === "person") following.current = true;
  }, [lines]);
  useEffect(() => {
    const box = log.current;
    if (box !== null && following.current) box.scrollTop = box.scrollHeight;
  }, [lines, answering]);
  function onScroll(): void {
    const box = log.current;
    if (box === null) return;
    following.current = box.scrollHeight - box.scrollTop - box.clientHeight < NEAR_END_PX;
  }
  return { ref: log, onScroll };
}
