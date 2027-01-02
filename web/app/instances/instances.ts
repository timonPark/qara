import type { StageKind, StageState } from "../stages";

/** 진행 단계. */
export type CurrentStage = { readonly kind: StageKind; readonly state: StageState };

/** `GET /instances` 의 한 줄. 여섯 단계를 모두 확정했으면 진행 단계가 없다. */
export type ListedInstance = {
  readonly id: number;
  readonly name: string;
  readonly created_at: string;
  readonly current: CurrentStage | null;
};

/** 상태를 계산한 단계 하나. */
export type StageStatus = CurrentStage & {
  readonly confirmed_at: string | null;
  readonly needs_recheck: boolean;
  readonly recheck_reason: string | null;
  /** 지금 결과물을 만드는 중인가. */
  readonly making: boolean;
};

/** `GET /instances/{id}` 의 답. 여섯 단계는 순서대로다. */
export type OpenedInstance = ListedInstance & { readonly stages: readonly StageStatus[] };

/** 이 인스턴스의 이 단계. */
export function stageIn({ stages }: OpenedInstance, kind: StageKind): StageStatus | undefined {
  return stages.find((stage) => stage.kind === kind);
}
