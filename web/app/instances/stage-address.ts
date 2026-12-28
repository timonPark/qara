import type { StageKind } from "../stages";

/** 어느 인스턴스의 어느 단계인가. */
export type StageAddress = { readonly instanceId: number; readonly stage: StageKind };

/** 이 단계에 딸린 주소. 예: `messages`, `agreements`, `confirm` */
export function stagePath({ instanceId, stage }: StageAddress, last: string): string {
  return `/api/instances/${instanceId}/stages/${stage}/${last}`;
}
