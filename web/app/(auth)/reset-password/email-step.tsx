import type { ReactNode } from "react";
import { sendResetCode } from "../../auth-api";
import type { Failure } from "../../failure";
import { FieldErrors, readField } from "../../form-fields";
import { type InputField, InputForm } from "../../ui/input-form";
import type { Send } from "../../ui/use-submit";
import { EMAIL_ERROR } from "../email-error";

type OnSent = (email: string) => void;

const FIELD_ERRORS = new FieldErrors<"invalid-email">({ "invalid-email": EMAIL_ERROR });

const FIELDS: readonly InputField[] = [
  {
    label: "이메일",
    name: "email",
    type: "email",
    autoComplete: "username",
    placeholder: "name@example.com",
  },
];

/** 코드를 받을 이메일을 넣는다. */
export function EmailStep({ onSent }: { readonly onSent: OnSent }): ReactNode {
  return (
    <InputForm
      note="가입한 이메일로 비밀번호를 다시 정할 코드를 보냅니다."
      fields={FIELDS}
      errors={FIELD_ERRORS}
      send={sendThen(onSent)}
      submitLabel="코드 보내기"
      busyLabel="코드를 보내는 중"
      failureTitle="코드를 보내지 못했어요"
      retry="코드 보내기를 다시 눌러 주세요."
    />
  );
}

/** 코드를 보내고 다음으로 넘어간다. */
function sendThen(onSent: OnSent): Send<Failure> {
  return async (form) => {
    const email = readField(form, "email").trim();
    const result = await sendResetCode(email);
    if (!result.ok) return result.failure;
    onSent(email);
    return null;
  };
}
