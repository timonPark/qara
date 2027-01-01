"use client";

import type { ReactNode } from "react";
import type { SlotProps } from "../stage-slots";
import { usePrototype } from "../versions/prototype-frame";
import { ConfirmStage } from "./confirm-stage";

/** 버전이 하나 이상 있어야 하는 프로토타입 단계의 확정. 합의는 없어도 된다. 버전을 다 읽기 전에는 비워 둔다. */
export function ConfirmPrototype(props: SlotProps): ReactNode {
  const { reading } = usePrototype();
  if (reading.kind !== "read") return null;
  const todo = reading.versions.length > 0 ? null : "프로토타입을 만들면 확정할 수 있습니다.";
  return <ConfirmStage {...props} todo={todo} />;
}
