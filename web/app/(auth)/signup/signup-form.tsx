"use client";

import { useRouter } from "next/navigation";
import { type FormEvent, useState } from "react";
import { type Failure, signUp } from "../../auth-api";
import { Alert } from "../../ui/alert";
import { Button, ButtonLink } from "../../ui/button";
import { ConnectionAlert } from "../../ui/connection-alert";
import { TextField } from "../../ui/text-field";
import styles from "../auth.module.css";
import { RECOVERY_CODE_PATH, usePendingLogin } from "../pending-login";

type FieldError = { field: "email" | "password" | "confirm"; message: string };

const FIELD_ERRORS: Record<string, FieldError> = {
  invalid_email: {
    field: "email",
    message: "이메일 주소를 확인해 주세요. 예: name@example.com",
  },
  email_taken: { field: "email", message: "이미 가입한 이메일입니다. 로그인해 주세요." },
  password_too_short: { field: "password", message: "비밀번호를 8자 이상으로 정해 주세요." },
  passwords_differ: { field: "confirm", message: "두 비밀번호가 서로 다릅니다." },
};

export function SignupForm() {
  const router = useRouter();
  const { setPending } = usePendingLogin();
  const [submitting, setSubmitting] = useState(false);
  const [failure, setFailure] = useState<Failure | null>(null);
  const fieldError = failure && "error" in failure ? FIELD_ERRORS[failure.error] : undefined;
  const errorOf = (field: FieldError["field"]) =>
    fieldError?.field === field ? fieldError.message : undefined;

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (submitting) return;
    const form = event.currentTarget;
    const data = new FormData(form);
    const email = String(data.get("email"));
    const password = String(data.get("password"));

    const fail = (failure: Failure) => {
      setFailure(failure);
      setSubmitting(false);
      const field = "error" in failure && FIELD_ERRORS[failure.error]?.field;
      if (field) form.querySelector<HTMLInputElement>(`[name=${field}]`)?.focus();
    };
    if (password !== data.get("confirm")) return fail({ ok: false, error: "passwords_differ" });

    setFailure(null);
    setSubmitting(true);
    const result = await signUp({ email, password });
    if (!result.ok) return fail(result);
    setPending({ email, password, recoveryCode: result.value.recoveryCode });
    router.replace(RECOVERY_CODE_PATH);
  }

  return (
    <>
      {/* 스크립트가 켜지기 전에 보내더라도 비밀번호가 주소에 붙지 않게 method 를 적는다. */}
      <form method="post" noValidate className={styles.form} onSubmit={submit}>
        <TextField
          label="이메일"
          name="email"
          type="email"
          autoComplete="username"
          placeholder="name@example.com"
          hint="로그인할 때 아이디로 씁니다."
          error={errorOf("email")}
        />
        <TextField
          label="비밀번호"
          name="password"
          type="password"
          autoComplete="new-password"
          hint="8자 이상"
          error={errorOf("password")}
        />
        <TextField
          label="비밀번호 확인"
          name="confirm"
          type="password"
          autoComplete="new-password"
          error={errorOf("confirm")}
        />
        {failure && "problem" in failure && (
          <ConnectionAlert state={failure.problem} next="가입하기를 다시 눌러 주세요" />
        )}
        {failure && "error" in failure && !fieldError && (
          <Alert title="가입하지 못했어요">
            <p>잠시 뒤 가입하기를 다시 눌러 주세요.</p>
          </Alert>
        )}
        <Button type="submit" kind="main" aria-disabled={submitting}>
          {submitting ? "가입하는 중" : "가입하기"}
        </Button>
      </form>
      <div className={styles.links}>
        <ButtonLink href="/login" kind="sub">
          이미 계정이 있어요
        </ButtonLink>
      </div>
    </>
  );
}
