/** 단계 종류마다 화면에 보일 이름. 순서대로다. */
export const STAGE_NAMES = {
  problem: "문제인식",
  definition: "문제정의",
  prototype: "프로토타입",
  prd: "PRD",
  trd: "TRD",
  design: "디자인",
} as const;

/** 단계 종류. */
export type StageKind = keyof typeof STAGE_NAMES;

/** 주소에 적힌 글자가 단계 종류인가. */
export function isStageKind(text: string): text is StageKind {
  return Object.hasOwn(STAGE_NAMES, text);
}

/** 단계의 상태. 서버가 계산한다. */
export type StageState = "confirmed" | "in_progress" | "recheck" | "waiting";

/** 상태마다 화면에 보일 이름. */
export const STATE_NAMES: Readonly<Record<StageState, string>> = {
  confirmed: "확정",
  in_progress: "진행 중",
  recheck: "다시 확인",
  waiting: "대기",
};

/** 결과물을 만드는 동안 상태의 이름 대신 보일 글자. 상태는 그대로다. */
export const MAKING_NAME = "만드는 중";
