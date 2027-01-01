import type { StageKind } from "./stages";

export const HOME_PATH = "/";
export const LOGIN_PATH = "/login";
export const SIGNUP_PATH = "/signup";
export const RESET_PASSWORD_PATH = "/reset-password";
export const AI_SETTINGS_PATH = "/settings/ai";

/** 인스턴스의 작업 화면. 단계를 정하지 않으면 진행 단계가 열린다. */
export function instancePath(id: number, stage?: StageKind): string {
  return stage === undefined ? `/instances/${id}` : `/instances/${id}/${stage}`;
}

/** 프로토타입 문서. AI 가 쓴 HTML 이라 화면이 아니라 보기 창의 프레임에서만 연다. */
export function prototypeDocumentPath(instanceId: number, number: number): string {
  return `/instances/${instanceId}/prototype/versions/${number}/document`;
}
