"use client";

import { createContext, type ReactNode, useContext, useState } from "react";
import { AgreementsFrame } from "../agreements/agreements-frame";
import type { FrameProps } from "../stage-slots";
import { type PrototypeVersions, usePrototypeVersions } from "./use-versions";

/** 두 자리가 함께 보는 것. 말을 받는 동안에는 만들지 않고, 만드는 동안에는 말을 보내지 않는다. */
type PrototypeWork = PrototypeVersions & {
  /** 대화에서 AI 의 답을 기다리는 중인가. */
  readonly talking: boolean;
  readonly setTalking: (talking: boolean) => void;
};

const WorkContext = createContext<PrototypeWork | null>(null);

/** 프로토타입 단계의 두 자리를 감싼다. 대화, 버전, 확정하는 버튼이 같은 버전들을 본다. */
export function PrototypeFrame(props: FrameProps): ReactNode {
  const versions = usePrototypeVersions(props.instance.id);
  const [talking, setTalking] = useState(false);
  return (
    <WorkContext value={{ ...versions, talking, setTalking }}>
      <AgreementsFrame {...props} />
    </WorkContext>
  );
}

/** 프로토타입 단계에서 하는 일. */
export function usePrototype(): PrototypeWork {
  const work = useContext(WorkContext);
  if (work === null) throw new Error("프로토타입 단계 밖에서는 프로토타입을 다룰 수 없다");
  return work;
}
