"use client";

import { createContext, type ReactNode, useContext } from "react";
import type { FrameProps } from "../stage-slots";
import { type PrdVersions, usePrdVersions } from "./use-prd-versions";
import { useViewedPrd, type ViewedPrd } from "./use-viewed-prd";

/** 두 자리가 함께 보는 것. */
type PrdWork = PrdVersions & {
  /** 지금 보는 버전. */
  readonly viewed: ViewedPrd;
};

const PrdContext = createContext<PrdWork | null>(null);

/** PRD 단계의 두 자리를 감싼다. 대화, 결과 문서, 확정하는 버튼이 같은 버전을 본다. */
export function PrdFrame({ instance, children }: FrameProps): ReactNode {
  const versions = usePrdVersions(instance.id);
  const { reading } = versions;
  const viewed = useViewedPrd(instance.id, reading.kind === "read" ? reading.latest : null);
  return <PrdContext value={{ ...versions, viewed }}>{children}</PrdContext>;
}

/** PRD 단계에서 하는 일. */
export function usePrd(): PrdWork {
  const prd = useContext(PrdContext);
  if (prd === null) throw new Error("PRD 단계 밖에서는 PRD 를 다룰 수 없다");
  return prd;
}
