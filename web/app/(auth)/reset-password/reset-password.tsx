"use client";

import { type ReactNode, useState } from "react";
import type { ReceivedCode } from "../../auth-api";
import { CodeStep } from "./code-step";
import { EmailStep } from "./email-step";
import { PasswordStep } from "./password-step";

/** 지금 할 일. 받은 코드는 브라우저 메모리에만 들고 있는다. 저장소나 주소에는 넣지 않는다. */
type Step =
  | { readonly kind: "email" }
  | { readonly kind: "code"; readonly email: string; readonly refused: boolean }
  | ({ readonly kind: "password" } & ReceivedCode);

/** 이메일 넣기 → 메일로 받은 코드 넣기 → 새 비밀번호 정하기. */
export function ResetPassword(): ReactNode {
  const [step, setStep] = useState<Step>({ kind: "email" });
  if (step.kind === "email") {
    return <EmailStep onSent={(email) => setStep({ kind: "code", email, refused: false })} />;
  }
  const { email } = step;
  if (step.kind === "code") {
    const onChecked = (code: string): void => setStep({ kind: "password", email, code });
    return <CodeStep email={email} refused={step.refused} onChecked={onChecked} />;
  }
  const onCodeRefused = (): void => setStep({ kind: "code", email, refused: true });
  return <PasswordStep received={step} onCodeRefused={onCodeRefused} />;
}
