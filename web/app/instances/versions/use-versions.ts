import { useRouter } from "next/navigation";
import { type RefObject, useEffect, useRef, useState } from "react";
import type { Failure } from "../../failure";
import type { Notice, TaskFailure } from "../../notices";
import { readAgreements } from "../agreements/agreements-api";
import type { StageAddress } from "../stage-address";
import { type ListedVersion, makeVersion, readVersions } from "./versions-api";

/** 단계의 결과물을 어디까지 읽었는가. `Work` 는 그 단계가 읽는 것이다. */
type Reading<Work> =
  | { readonly kind: "reading" }
  | { readonly kind: "failed"; readonly failure: Failure }
  | ({ readonly kind: "read" } & Work);

/** 프로토타입 단계가 읽는 것. */
type OpenedPrototype = {
  /** 번호 순서다. */
  readonly versions: readonly ListedVersion[];
  /** 문제정의에 버리지 않은 합의가 있는가. */
  readonly hasDefinition: boolean;
};

/** 마지막으로 만들지 못한 까닭. 시작하기도 전에 거절됐거나, 만들다가 실패했다. */
export type MakeTrouble =
  | { readonly kind: "refused"; readonly failure: Failure }
  | { readonly kind: "failed"; readonly failure: TaskFailure };

/** 첫 버전을 만드는 일. */
export type Making = {
  /** 만드는 중이면 지금까지 받은 글자 수. */
  readonly written: number | null;
  readonly trouble: MakeTrouble | null;
  readonly make: () => Promise<void>;
};

/** 단계의 버전들과, 그것을 만드는 방법. */
export type StageVersions<Work> = Making & {
  readonly reading: Reading<Work>;
  /** 다시 읽은 횟수. 버전이 생기면 대화에도 말이 남으므로, 대화도 이때 다시 읽는다. */
  readonly revision: number;
};

/** 프로토타입의 버전들과, 그것을 만드는 방법. */
export type PrototypeVersions = StageVersions<OpenedPrototype>;

/** 이 인스턴스의 프로토타입의 버전을 읽고 만든다. */
export function usePrototypeVersions(instanceId: number): PrototypeVersions {
  return useStageVersions({ instanceId, stage: "prototype" }, openPrototype);
}

/** 이 단계의 버전을 읽고 만든다. 화면을 벗어나면 만들기를 멈춘다. `open` 은 그릴 때마다 새로 만들지 않은 것을 준다. */
export function useStageVersions<Work>(
  { instanceId, stage }: StageAddress,
  open: (instanceId: number) => Promise<Reading<Work>>,
): StageVersions<Work> {
  const router = useRouter();
  const [reading, setReading] = useState<Reading<Work>>({ kind: "reading" });
  const [revision, setRevision] = useState(0);
  const leaving = useOpening(instanceId, open, setReading);
  async function readAgain(): Promise<void> {
    setReading(await open(instanceId));
    setRevision((before) => before + 1);
    // 버전이 생기면 서버가 이 단계의 다시 확인을 표시하거나 지운다.
    router.refresh();
  }
  return { reading, revision, ...useMaking({ instanceId, stage }, leaving, readAgain) };
}

/** 버전을 읽어 보여 주고, 화면을 벗어나면 끊는 것을 돌려준다. */
function useOpening<Opened>(
  instanceId: number,
  open: (instanceId: number) => Promise<Opened>,
  show: (opened: Opened) => void,
): RefObject<AbortController> {
  const leaving = useRef(new AbortController());
  useEffect(() => {
    const controller = new AbortController();
    leaving.current = controller;
    void open(instanceId).then((opened) => {
      if (!controller.signal.aborted) show(opened);
    });
    return () => controller.abort();
  }, [instanceId, open, show]);
  return leaving;
}

/** 첫 버전을 만든다. 만들어졌으면 버전을 다시 읽는다. */
function useMaking(
  address: StageAddress,
  leaving: RefObject<AbortController>,
  readAgain: () => Promise<void>,
): Making {
  const [written, setWritten] = useState<number | null>(null);
  const [trouble, setTrouble] = useState<MakeTrouble | null>(null);
  async function make(): Promise<void> {
    const { signal } = leaving.current;
    setWritten(0);
    setTrouble(null);
    for await (const notice of makeVersion(address, signal)) {
      if (notice.event === "progress") setWritten(notice.data.done ?? 0);
      if (isMade(notice)) await readAgain();
      else setTrouble(troubleIn(notice));
    }
    setWritten(null);
  }
  return { written, trouble, make };
}

/** 첫 버전이 있다는 알림인가. 다른 창에서 먼저 만들어 거절된 것도 그렇다. */
function isMade(notice: Notice): boolean {
  return notice.event === "done" || (notice.event === "refused" && notice.data === "has-versions");
}

/** 이 알림에 담긴, 만들지 못한 까닭. 실패를 알리는 것이 아니면 없다. */
function troubleIn(notice: Notice): MakeTrouble | null {
  if (notice.event === "refused") return { kind: "refused", failure: notice.data };
  return notice.event === "failed" ? { kind: "failed", failure: notice.data } : null;
}

/** 버전과, 만들 수 있는지를 정하는 문제정의의 합의를 함께 읽는다. */
async function openPrototype(instanceId: number): Promise<Reading<OpenedPrototype>> {
  const [versions, definition] = await Promise.all([
    readVersions({ instanceId, stage: "prototype" }),
    readAgreements({ instanceId, stage: "definition" }),
  ]);
  if (!versions.ok) return { kind: "failed", failure: versions.failure };
  if (!definition.ok) return { kind: "failed", failure: definition.failure };
  const hasDefinition = definition.value.some(({ state }) => state === "agreed");
  return { kind: "read", versions: versions.value, hasDefinition };
}
