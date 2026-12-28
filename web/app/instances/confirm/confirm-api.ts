import { exchangeJson, type Result } from "../../send-json";
import type { OpenedInstance } from "../instances";
import { type StageAddress, stagePath } from "../stage-address";

/** 이 단계를 확정한다. 확정한 뒤의 인스턴스를 돌려준다. */
export function confirmStage(address: StageAddress): Promise<Result<OpenedInstance>> {
  return exchangeJson("POST", stagePath(address, "confirm"), {});
}
