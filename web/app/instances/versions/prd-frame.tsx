"use client";

import { createContext, type ReactNode, useContext } from "react";
import type { FrameProps } from "../stage-slots";
import { type PrdVersions, usePrdVersions } from "./use-prd-versions";

const PrdContext = createContext<PrdVersions | null>(null);

/** PRD 단계의 두 자리를 감싼다. 대화, 결과 문서, 확정하는 버튼이 같은 버전을 본다. */
export function PrdFrame({ instance, children }: FrameProps): ReactNode {
  return <PrdContext value={usePrdVersions(instance.id)}>{children}</PrdContext>;
}

/** PRD 단계에서 하는 일. */
export function usePrd(): PrdVersions {
  const prd = useContext(PrdContext);
  if (prd === null) throw new Error("PRD 단계 밖에서는 PRD 를 다룰 수 없다");
  return prd;
}
