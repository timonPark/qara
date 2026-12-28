import type { StageKind } from "../../stages";

/** 단계의 내용을 바꾸어 달라진 것. 서버가 바꾼 답에 함께 준다. */
export type Aftermath = {
  /** 바꾼 단계의 확정이 풀렸는가. */
  readonly unconfirmed: boolean;
  /** 다시 확인이 표시된 뒤 단계들. */
  readonly recheck: readonly StageKind[];
};
