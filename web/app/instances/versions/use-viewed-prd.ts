import { useState } from "react";
import type { Failure } from "../../failure";
import { readVersion, type Version } from "./versions-api";

/** 보려는 버전의 내용을 어디까지 읽었는가. */
type Opening =
  | { readonly kind: "reading" }
  | { readonly kind: "failed"; readonly failure: Failure }
  | { readonly kind: "read"; readonly version: Version };

/** 지금 보는 PRD 의 버전. */
export type ViewedPrd = {
  /** 아직 쓰지 않았으면 없다. */
  readonly number: number | null;
  /** 확정되고 고쳐지는 것은 언제나 최신 버전이다. */
  readonly isLatest: boolean;
  /** 이 버전을 사람이 골랐는가. */
  readonly isPicked: boolean;
  readonly opening: Opening;
  /** 이 번호의 버전을 본다. */
  readonly view: (number: number) => void;
};

/** 골라 둔 버전. */
type Picked = {
  readonly number: number;
  /** 골랐을 때의 최신 번호. 새 버전이 생기면 달라지고, 그러면 고른 것은 쓰이지 않는다. */
  readonly latest: number;
  readonly opening: Opening;
};

/** 최신 버전을 보여 주다가, 고르면 그 버전을 읽어 보여 준다. 새 버전이 생기면 다시 최신 버전을 보여 준다. */
export function useViewedPrd(instanceId: number, latest: Version | null): ViewedPrd {
  const [picked, setPicked] = useState<Picked | null>(null);
  async function view(number: number): Promise<void> {
    if (latest === null) return;
    const now: Picked = { number, latest: latest.number, opening: openingOf(latest, number) };
    setPicked(now);
    if (number === latest.number) return;
    const opening = await openVersion(instanceId, number);
    // 읽는 사이에 다른 버전을 골랐으면 그것을 덮지 않는다.
    setPicked((shown) => (shown === now ? { ...now, opening } : shown));
  }
  const isPicked = picked !== null && picked.latest === latest?.number;
  const number = isPicked ? picked.number : (latest?.number ?? null);
  const opening = isPicked ? picked.opening : openingOf(latest, number);
  return { number, isLatest: latest !== null && number === latest.number, isPicked, opening, view };
}

/** 최신 버전은 이미 읽어 두었고, 다른 버전은 이제 읽는다. */
function openingOf(latest: Version | null, number: number | null): Opening {
  if (latest === null || latest.number !== number) return { kind: "reading" };
  return { kind: "read", version: latest };
}

/** 이 번호의 PRD 를 내용까지 읽는다. */
async function openVersion(instanceId: number, number: number): Promise<Opening> {
  const read = await readVersion({ instanceId, stage: "prd" }, number);
  if (!read.ok) return { kind: "failed", failure: read.failure };
  return { kind: "read", version: read.value };
}
