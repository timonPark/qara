"use client";

import type { ReactNode } from "react";
import { type InputField, InputForm } from "../../ui/input-form";
import { register, SIGNUP_FIELD_ERRORS } from "./register";

const FIELDS: readonly InputField[] = [
  {
    label: "이메일",
    name: "email",
    type: "email",
    autoComplete: "username",
    placeholder: "name@example.com",
    hint: "로그인할 때 아이디로 씁니다.",
  },
  {
    label: "비밀번호",
    name: "password",
    type: "password",
    autoComplete: "new-password",
    hint: "8자 이상",
  },
  {
    label: "비밀번호 확인",
    name: "confirm",
    type: "password",
    autoComplete: "new-password",
  },
];

/** 회원가입 입력창과 버튼. */
export function SignupForm(): ReactNode {
  return (
    <InputForm
      fields={FIELDS}
      errors={SIGNUP_FIELD_ERRORS}
      send={register}
      submitLabel="가입하기"
      busyLabel="가입하는 중"
      failureTitle="가입하지 못했어요"
      retry="가입하기를 다시 눌러 주세요."
    />
  );
}
