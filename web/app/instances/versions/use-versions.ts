import { useRouter } from "next/navigation";
import { type RefObject, useCallback, useEffect, useRef, useState } from "react";
import type { Failure } from "../../failure";
import { readAgreements } from "../agreements/agreements-api";
import { type MakingState, useMaking } from "./use-making";
import { type ListedVersion, readVersions } from "./versions-api";

/** 버전을 어디까지 읽었는가. */
type Reading =
  | { readonly kind: "reading" }
  | { readonly kind: "failed"; readonly failure: Failure }
  | {
      readonly kind: "read";
      /** 번호 순서다. */
      readonly versions: readonly ListedVersion[];
      /** 문제정의에 버리지 않은 합의가 있는가. */
      readonly hasDefinition: boolean;
    };

/** 프로토타입의 버전들과, 그것을 만드는 방법. */
export type PrototypeVersions = MakingState & {
  readonly reading: Reading;
  /** 다시 읽은 횟수. 버전이 생기면 대화에도 말이 남으므로, 대화도 이때 다시 읽는다. */
  readonly revision: number;
  /** 대화가 내 말로 끝났는가. 버전이 있으면 그 말은 버전이 되지 못한 피드백이다. */
  readonly endsWithMine: boolean;
  readonly setEndsWithMine: (endsWithMine: boolean) => void;
  /** 버전과 대화를 다시 읽는다. 그릴 때마다 새로 만들지 않는다. */
  readonly readAgain: () => Promise<void>;
};

/** 이 인스턴스의 프로토타입의 버전을 읽고 만든다. 화면을 벗어나면 만들기를 멈춘다. */
export function usePrototypeVersions(instanceId: number): PrototypeVersions {
  const router = useRouter();
  const [reading, setReading] = useState<Reading>({ kind: "reading" });
  const [revision, setRevision] = useState(0);
  const [endsWithMine, setEndsWithMine] = useState(false);
  const leaving = useOpening(instanceId, setReading);
  const readAgain = useCallback(async (): Promise<void> => {
    setReading(await open(instanceId));
    setRevision((before) => before + 1);
    // 버전이 생겼으면 마지막 말은 AI 의 말이다. 대화를 다 읽기를 기다리면 그사이 틀린 안내가 보인다.
    setEndsWithMine(false);
    // 버전이 생기면 서버가 단계들의 다시 확인을 표시하거나 지운다.
    router.refresh();
  }, [instanceId, router]);
  const making = useMaking({ instanceId, leaving, readAgain });
  return { reading, revision, endsWithMine, setEndsWithMine, readAgain, ...making };
}

/** 처음 한 번 읽어 보이고, 화면을 벗어나면 끊는 것을 돌려준다. */
function useOpening(
  instanceId: number,
  show: (reading: Reading) => void,
): RefObject<AbortController> {
  const leaving = useRef(new AbortController());
  useEffect(() => {
    const controller = new AbortController();
    leaving.current = controller;
    void open(instanceId).then((opened) => {
      if (!controller.signal.aborted) show(opened);
    });
    return () => controller.abort();
  }, [instanceId, show]);
  return leaving;
}

/** 버전과, 만들 수 있는지를 정하는 문제정의의 합의를 함께 읽는다. */
async function open(instanceId: number): Promise<Reading> {
  const [versions, definition] = await Promise.all([
    readVersions({ instanceId, stage: "prototype" }),
    readAgreements({ instanceId, stage: "definition" }),
  ]);
  if (!versions.ok) return { kind: "failed", failure: versions.failure };
  if (!definition.ok) return { kind: "failed", failure: definition.failure };
  const hasDefinition = definition.value.some(({ state }) => state === "agreed");
  return { kind: "read", versions: versions.value, hasDefinition };
}
