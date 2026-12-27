import { type Result, sendJson } from "../../send-json";
import type { StageAddress } from "../conversation/talk-api";
import type { OpenedInstance } from "../instances";

/** 이 단계를 확정한다. 확정한 뒤의 인스턴스를 돌려준다. 답이 도중에 끊긴 것도 서버에 연결하지 못한 것이다. */
export async function confirmStage(address: StageAddress): Promise<Result<OpenedInstance>> {
  const { instanceId, stage } = address;
  const path = `/api/instances/${instanceId}/stages/${stage}/confirm`;
  const answer = await sendJson("POST", path, {});
  if (!answer.ok) return answer;
  try {
    return { ok: true, value: await answer.value.json() };
  } catch {
    return { ok: false, failure: "server-down" };
  }
}
