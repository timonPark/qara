import { type StageVersions, type StageWork, useStageVersions } from "./use-versions";
import { type ListedVersion, readVersion, readVersions, type Version } from "./versions-api";

/** PRD 단계가 읽는 것. */
type OpenedPrd = {
  /** 번호 순서다. */
  readonly versions: readonly ListedVersion[];
  /** 가장 최신 버전. 아직 쓰지 않았으면 없다. */
  readonly latest: Version | null;
};

/** PRD 의 버전들과, 그것을 쓰는 방법. */
export type PrdVersions = StageVersions<OpenedPrd>;

const PRD_WORK: StageWork<OpenedPrd> = {
  open: openPrd,
  isUnmade: ({ latest }) => latest === null,
};

/** 이 인스턴스의 PRD 의 버전들을 읽고 쓴다. */
export function usePrdVersions(instanceId: number): PrdVersions {
  return useStageVersions({ instanceId, stage: "prd" }, PRD_WORK);
}

/** 버전들을 읽고, 가장 최신 것은 내용까지 읽는다. */
async function openPrd(instanceId: number): Promise<PrdVersions["reading"]> {
  const address = { instanceId, stage: "prd" } as const;
  const versions = await readVersions(address);
  if (!versions.ok) return { kind: "failed", failure: versions.failure };
  const last = versions.value.at(-1);
  if (last === undefined) return { kind: "read", versions: [], latest: null };
  const latest = await readVersion(address, last.number);
  if (!latest.ok) return { kind: "failed", failure: latest.failure };
  return { kind: "read", versions: versions.value, latest: latest.value };
}
