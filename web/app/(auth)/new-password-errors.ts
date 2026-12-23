import type { FieldError } from "../form-fields";

/** 새로 정하는 비밀번호의 문제. */
export type NewPasswordProblem = "password-too-short" | "passwords-differ";

/** 비밀번호를 새로 정하는 화면들이 함께 쓰는 안내. */
export const NEW_PASSWORD_ERRORS: Readonly<Record<NewPasswordProblem, FieldError>> = {
  "password-too-short": {
    name: "password",
    message: "비밀번호를 8자 이상으로 정해 주세요.",
  },
  "passwords-differ": { name: "confirm", message: "두 비밀번호가 서로 다릅니다." },
};
