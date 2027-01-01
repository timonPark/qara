"use client";

import type { ReactNode } from "react";
import type { SlotProps } from "../stage-slots";
import { usePrototype } from "../versions/prototype-frame";
import { ConfirmStage } from "./confirm-stage";

/** 버전이 하나 이상 있어야 하는 프로토타입 단계의 확정. 합의는 없어도 된다. 버전을 다 읽기 전에는 비워 둔다. */
export function ConfirmPrototype(props: SlotProps): ReactNode {
  const { reading, making } = usePrototype();
  if (reading.kind !== "read") return null;
  const todo = todoBeforeConfirming(reading.versions.length > 0, making !== null);
  return <ConfirmStage {...props} todo={todo} />;
}

/** 확정하기 전에 할 일. 확정한 뒤에 새 버전이 저장되면 다음 단계가 옛 버전으로 만들어지므로, 만드는 동안에는 기다리게 한다. */
function todoBeforeConfirming(hasVersion: boolean, making: boolean): string | null {
  if (!hasVersion) return "프로토타입을 만들면 확정할 수 있습니다.";
  return making ? "새 버전을 다 만든 뒤에 확정할 수 있습니다." : null;
}
