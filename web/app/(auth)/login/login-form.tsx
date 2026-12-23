"use client";

import type { ReactNode } from "react";
import { Alert } from "../../ui/alert";
import { type InputField, InputForm, type OwnAlert } from "../../ui/input-form";
import { LOGIN_FIELD_ERRORS, submitLogin } from "./submit-login";

const FIELDS: readonly InputField[] = [
  {
    label: "이메일",
    name: "email",
    type: "email",
    autoComplete: "username",
    placeholder: "name@example.com",
  },
  { label: "비밀번호", name: "password", type: "password", autoComplete: "current-password" },
];

const FAILURE_TITLE = "로그인하지 못했어요";

/**
 * 이메일과 비밀번호 가운데 어느 쪽이 틀렸는지는 말하지 않는다.
 * 어느 쪽이 틀렸든 늘 비밀번호 칸으로 간다. 다시 넣기 쉽게 할 뿐, 틀린 칸을 알리는 것이 아니다.
 */
const WRONG_CREDENTIALS: OwnAlert = {
  problem: "invalid-credentials",
  focus: "password",
  alert: (
    <Alert title={FAILURE_TITLE}>
      <p>이메일이나 비밀번호가 맞지 않습니다. 확인하고 다시 넣어 주세요.</p>
    </Alert>
  ),
};

/** 로그인 입력창과 버튼. */
export function LoginForm(): ReactNode {
  return (
    <InputForm
      fields={FIELDS}
      errors={LOGIN_FIELD_ERRORS}
      send={submitLogin}
      submitLabel="로그인"
      busyLabel="로그인하는 중"
      failureTitle={FAILURE_TITLE}
      retry="로그인을 다시 눌러 주세요."
      ownAlert={WRONG_CREDENTIALS}
    />
  );
}
