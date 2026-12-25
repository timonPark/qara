import type { ReactNode } from "react";
import { Button } from "../ui/button";
import { type InputField, InputForm } from "../ui/input-form";
import { createInstance, NEW_INSTANCE_ERRORS } from "./create-instance";

const FIELDS: readonly InputField[] = [
  {
    label: "앱 이름",
    name: "name",
    type: "text",
    autoComplete: "off",
    autoFocus: true,
    hint: "100자 이하",
  },
  {
    label: "지금 불편한 점",
    name: "first_message",
    type: "multiline",
    autoComplete: "off",
    hint: "문제인식 단계의 첫 말로 남습니다.",
  },
];

/** 새 인스턴스의 이름과 지금 불편한 점을 받는 폼. */
export function NewInstanceForm({ onCancel }: { readonly onCancel: () => void }): ReactNode {
  return (
    <InputForm
      fields={FIELDS}
      errors={NEW_INSTANCE_ERRORS}
      send={createInstance}
      submitLabel="인스턴스 만들기"
      busyLabel="만드는 중"
      besideSubmit={<Button onClick={onCancel}>취소</Button>}
      failureTitle="인스턴스를 만들지 못했어요"
      retry="인스턴스 만들기를 다시 눌러 주세요."
    />
  );
}
