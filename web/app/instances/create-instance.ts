import type { Failure, InstanceInputRefusal } from "../failure";
import { FieldErrors, readField } from "../form-fields";
import { openNext } from "../open-fresh";
import { instancePath } from "../paths";
import { sendJson } from "../send-json";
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
  const result = await sendJson("POST", "/api/instances", { name, first_message });
  if (!result.ok) return result.failure;
  const { id }: Created = await result.value.json();
  expectFirstAnswer(id);
  openNext(instancePath(id));
  return null;
}
