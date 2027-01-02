import type { Failure } from "../../failure";
import { type Notice, watchNotices } from "../../notices";
import { sendJson } from "../../send-json";
import { type StageAddress, stagePath } from "../stage-address";

/** 서버가 만들고 있는 것을 이어서 본다. 마지막 만들기가 실패했으면 그 까닭을 보고, 둘 다 아니면 볼 것이 없다. */
export function watchMaking(address: StageAddress, signal: AbortSignal): AsyncGenerator<Notice> {
  return watchNotices(stagePath(address, "making"), signal);
}

/** 만들기를 멈춘다. 멈추지 못했으면 까닭을 돌려준다. */
export async function stopMaking(address: StageAddress): Promise<Failure | null> {
  const stopped = await sendJson("DELETE", stagePath(address, "making"), {});
  return stopped.ok ? null : stopped.failure;
}
