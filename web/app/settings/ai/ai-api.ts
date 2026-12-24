import type { Failure } from "../../failure";
import { openFresh } from "../../open-fresh";
import { LOGIN_PATH } from "../../paths";
import { getJson, type Result, sendJson } from "../../send-json";
import type { CliStatus, Levels, Method, Provider } from "./settings";

/** 저장할 연결. 빼면 저장된 값이 그대로 남고, 모델 이름은 빈 글자면 지워진다. */
export type NewConnection = {
  readonly method: Method;
  readonly api_key?: string;
  readonly model?: string;
};

/** 연결할 AI 를 바꾼다. 막혔으면 이유를 돌려준다. */
export function chooseProvider(provider: Provider): Promise<Failure | null> {
  return send("PUT", "/api/ai/settings", { provider });
}

/** 보낸 단계의 답변 수준만 바꾼다. 막혔으면 이유를 돌려준다. */
export function saveLevels(change: Partial<Levels>): Promise<Failure | null> {
  return send("PUT", "/api/ai/levels", change);
}

/** 이 AI 의 연결을 저장한다. 막혔으면 이유를 돌려준다. */
export function saveConnection(
  provider: Provider,
  connection: NewConnection,
): Promise<Failure | null> {
  return send("PUT", `/api/ai/connections/${provider}`, connection);
}

/** 이 AI 에 저장한 API 키만 지운다. 막혔으면 이유를 돌려준다. */
export function deleteApiKey(provider: Provider): Promise<Failure | null> {
  return send("DELETE", `/api/ai/connections/${provider}/api-key`, {});
}

/** 이 AI 의 구독 연결이 쓰는 CLI 의 상태를 읽는다. */
export async function readCliStatus(provider: Provider): Promise<Result<CliStatus>> {
  const result = await getJson<CliStatus>(`/api/ai/cli/${provider}`);
  if (!result.ok && result.failure === "not-logged-in") openFresh(LOGIN_PATH);
  return result;
}

/** 보내고, 막혔으면 이유를 돌려준다. 그사이 로그아웃됐으면 로그인 화면을 연다. */
async function send(method: "PUT" | "DELETE", path: string, content: object): Promise<Failure | null> {
  const result = await sendJson(method, path, content);
  if (result.ok) return null;
  if (result.failure === "not-logged-in") openFresh(LOGIN_PATH);
  return result.failure;
}
