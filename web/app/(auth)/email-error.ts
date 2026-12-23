import type { FieldError } from "../form-fields";

/** 이메일을 비웠거나 형식이 틀렸을 때, 로그인하기 전의 화면들이 함께 쓰는 안내. */
export const EMAIL_ERROR: FieldError = {
  name: "email",
  message: "이메일 주소를 확인해 주세요. 예: name@example.com",
};
