import type { Failure, InstanceInputRefusal } from "../failure";
import { FieldErrors, readField } from "../form-fields";
import { openFresh, openNext } from "../open-fresh";
import { HOME_PATH, instancePath } from "../paths";
import { readJson, type Result, sendJson } from "../send-json";
import { expectFirstAnswer } from "./conversation/first-answer";

/** 입력창을 고치면 되는 문제와 안내. */
export const NEW_INSTANCE_ERRORS = new FieldErrors<InstanceInputRefusal>({
  "name-missing": { name: "name", message: "앱 이름을 적어 주세요." },
  "name-too-long": { name: "name", message: "앱 이름을 100자 이하로 줄여 주세요." },
  "first-message-missing": {
    name: "first_message",
    message: "지금 불편한 점을 적어 주세요. 한 문장이어도 됩니다.",
  },
});

/** 만든 인스턴스를 알리는 답 가운데 쓰는 칸. */
type Created = { readonly id: number };

/** 인스턴스를 만들고 그 작업 화면으로 넘어간다. 막혔으면 이유를 돌려준다. */
export async function createInstance(form: HTMLFormElement): Promise<Failure | null> {
  const [name, first_message] = [readField(form, "name"), readField(form, "first_message")];
  const answer = await sendJson("POST", "/api/instances", { name, first_message });
  if (!answer.ok) return answer.failure;
  openCreated(await readJson<Created>(answer.value));
  return null;
}

/** 만든 인스턴스의 작업 화면을 연다. 답이 도중에 끊겨 번호를 모르면, 다시 만들지 않게 목록을 새로 받아 보여 준다. */
function openCreated(created: Result<Created>): void {
  if (!created.ok) return openFresh(HOME_PATH);
  expectFirstAnswer(created.value.id);
  openNext(instancePath(created.value.id));
}
