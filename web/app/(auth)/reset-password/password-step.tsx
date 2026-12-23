import type { ReactNode } from "react";
import { type ReceivedCode, resetPassword } from "../../auth-api";
import type { Failure } from "../../failure";
import { FieldErrors, readField } from "../../form-fields";
import { openFresh } from "../../open-fresh";
import { HOME_PATH } from "../../paths";
import { type InputField, InputForm } from "../../ui/input-form";
import type { Send } from "../../ui/use-submit";
import { NEW_PASSWORD_ERRORS, type NewPasswordProblem } from "../new-password-errors";

type Problem = Failure | NewPasswordProblem;

type PasswordStepProps = {
  readonly received: ReceivedCode;
  /** 그사이 코드를 못 쓰게 됐을 때. */
  readonly onCodeRefused: () => void;
};

const FIELD_ERRORS = new FieldErrors<NewPasswordProblem>(NEW_PASSWORD_ERRORS);

const FIELDS: readonly InputField[] = [
  {
    label: "새 비밀번호",
    name: "password",
    type: "password",
    autoComplete: "new-password",
    autoFocus: true,
    hint: "8자 이상",
  },
  {
    label: "새 비밀번호 확인",
    name: "confirm",
    type: "password",
    autoComplete: "new-password",
  },
];

/** 새 비밀번호를 정한다. 바뀌면 로그인된 첫 화면으로 간다. */
export function PasswordStep(props: PasswordStepProps): ReactNode {
  return (
    <InputForm
      note="바꾸면 로그인해 있던 다른 브라우저는 모두 로그아웃됩니다."
      fields={FIELDS}
      errors={FIELD_ERRORS}
      send={changeWith(props)}
      submitLabel="비밀번호 바꾸기"
      busyLabel="비밀번호를 바꾸는 중"
      failureTitle="비밀번호를 바꾸지 못했어요"
      retry="비밀번호 바꾸기를 다시 눌러 주세요."
    />
  );
}

/** 비밀번호를 바꾼다. 코드를 못 쓰게 됐으면 코드를 넣는 곳으로 돌려보낸다. */
function changeWith({ received, onCodeRefused }: PasswordStepProps): Send<Problem> {
  return async (form) => {
    const problem = await change(form, received);
    if (problem === null) openFresh(HOME_PATH);
    if (problem === "invalid-code") onCodeRefused();
    return problem;
  };
}

/** 두 비밀번호가 다르면 서버에 보내지 않는다. */
async function change(form: HTMLFormElement, received: ReceivedCode): Promise<Problem | null> {
  const newPassword = readField(form, "password");
  if (newPassword !== readField(form, "confirm")) return "passwords-differ";
  const result = await resetPassword(received, newPassword);
  return result.ok ? null : result.failure;
}
