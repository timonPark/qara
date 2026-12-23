import type { ReactNode, RefObject } from "react";
import type { AiInputRefusal, Failure } from "../../failure";
import { clearField, FieldErrors, readField } from "../../form-fields";
import { type InputField, InputForm } from "../../ui/input-form";
import { type NewConnection, saveConnection } from "./ai-api";
import { DeleteKey } from "./delete-key";
import type { Connection, ConnectionChange, Method } from "./settings";

/** 입력창을 고치면 되는 문제. */
const FIELD_ERRORS = new FieldErrors<AiInputRefusal>({
  "invalid-api-key": {
    name: "api_key",
    message: "API 키를 확인해 주세요. 영문, 숫자, 기호로 300자까지 넣을 수 있습니다.",
  },
  "model-too-long": { name: "model", message: "모델 이름은 100자까지 넣을 수 있습니다." },
});

type ConnectionFormProps = {
  readonly formRef: RefObject<HTMLFormElement | null>;
  /** 저장된 연결. */
  readonly saved: Connection;
  /** 지금 고른 연결 방식. 아직 저장하지 않았을 수 있다. */
  readonly method: Method;
  /** 저장된 연결의 이 칸들이 바뀌었다. */
  readonly onChange: (change: ConnectionChange) => void;
};

/** 저장 버튼과 결과를 알리는 글. */
const TEXTS = {
  submitLabel: "저장",
  busyLabel: "저장하는 중",
  doneLabel: "저장했습니다.",
  failureTitle: "저장하지 못했어요",
  retry: "저장을 다시 눌러 주세요.",
} as const;

/** 고른 연결 방식에 필요한 값을 받아 저장한다. */
export function ConnectionForm(props: ConnectionFormProps): ReactNode {
  const { formRef, saved, method, onChange } = props;
  const onKeyDeleted = (): void => onChange({ has_api_key: false });
  const deleteKey = <DeleteKey provider={saved.provider} onDeleted={onKeyDeleted} />;
  const apiFields = [keyField(saved.has_api_key && deleteKey), modelField(saved.model ?? "")];
  return (
    <InputForm
      formRef={formRef}
      fields={method === "api" ? apiFields : []}
      errors={FIELD_ERRORS}
      send={(form) => save(form, props)}
      {...TEXTS}
    />
  );
}

/** 넣은 값을 저장하고, 저장한 키는 화면에서 지운다. 막혔으면 이유를 돌려준다. */
async function save(
  form: HTMLFormElement,
  { saved, method, onChange }: ConnectionFormProps,
): Promise<Failure | null> {
  const typed = readConnection(form, method);
  const failure = await saveConnection(saved.provider, typed);
  if (failure !== null) return failure;
  clearField(form, "api_key");
  onChange(changeOf(typed));
  return null;
}

/** API 키 입력창. 저장된 키가 있으면 있다는 것만 알리고 지우는 버튼을 둔다. */
function keyField(deleteKey: ReactNode): InputField {
  const stored = "키가 저장돼 있습니다. 새 키를 넣고 저장하면 바뀝니다.";
  const none = "저장된 키가 없습니다. 내 컴퓨터에만 암호화해 보관하고 다시 보여 주지 않습니다.";
  return {
    label: "API 키",
    name: "api_key",
    type: "password",
    // 브라우저가 qara 의 비밀번호를 채워 넣지 않게 한다. off 는 비밀번호 칸에서 통하지 않는다.
    autoComplete: "new-password",
    spellCheck: false,
    hint: deleteKey ? stored : none,
    action: deleteKey,
  };
}

/** 모델 이름 입력창. */
function modelField(defaultValue: string): InputField {
  return {
    label: "모델 이름",
    name: "model",
    type: "text",
    autoComplete: "off",
    placeholder: "비워 두면 기본 모델",
    defaultValue,
  };
}

/** 폼에 넣은 값. 키 칸이 비어 있으면 저장된 키를 그대로 두려고 보내지 않는다. */
function readConnection(form: HTMLFormElement, method: Method): NewConnection {
  if (method !== "api") return { method };
  const apiKey = readField(form, "api_key");
  const model = readField(form, "model").trim();
  return apiKey === "" ? { method, model } : { method, model, api_key: apiKey };
}

/** 화면에 저장하지 않은 값이 있는가. */
export function hasUnsaved(form: HTMLFormElement | null, method: Method, saved: Connection): boolean {
  if (form === null) return false;
  const typed = readConnection(form, method);
  const modelChanged = typed.model !== undefined && typed.model !== (saved.model ?? "");
  return method !== saved.method || typed.api_key !== undefined || modelChanged;
}

/** 저장하며 바뀐 칸들. 키를 보내지 않았으면 키에 관해서는 바뀐 것이 없다. */
function changeOf({ method, model, api_key }: NewConnection): ConnectionChange {
  return {
    method,
    ...(model !== undefined && { model: model || null }),
    ...(api_key !== undefined && { has_api_key: true }),
  };
}
