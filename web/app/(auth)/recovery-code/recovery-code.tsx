"use client";

import { useRouter } from "next/navigation";
import { type FormEvent, useEffect, useRef, useState } from "react";
import { type Failure, logIn } from "../../auth-api";
import type { ConnectionState } from "../../health";
import { Alert } from "../../ui/alert";
import { Button } from "../../ui/button";
import { ConnectionAlert } from "../../ui/connection-alert";
import styles from "../auth.module.css";
import { type PendingLogin, usePendingLogin } from "../pending-login";

/** 들고 있는 코드가 있을 때만 보여 준다. 새로 고치거나 주소로 바로 열면 로그인 화면으로 보낸다. */
export function RecoveryCode({ connection }: { connection: ConnectionState }) {
  const router = useRouter();
  const { pending } = usePendingLogin();
  const leave = pending === null && connection === "ok";
  useEffect(() => {
    if (leave) router.replace("/login");
  }, [leave, router]);

  // 연결이 끊겼어도 들고 있는 코드는 보여 준다. 다시 볼 수 없기 때문이다.
  if (pending) return <RecoveryCodeForm pending={pending} />;
  if (connection === "ok") return null;
  return (
    <>
      <h1 className={styles.title}>복구 코드</h1>
      <ConnectionAlert state={connection} />
    </>
  );
}

function RecoveryCodeForm({ pending }: { pending: PendingLogin }) {
  const { recoveryCode, email, password } = pending;
  const router = useRouter();
  const title = useRef<HTMLHeadingElement>(null);
  const [copied, setCopied] = useState("");
  const [notKept, setNotKept] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [failure, setFailure] = useState<Failure | null>(null);

  useEffect(() => title.current?.focus(), []);

  async function copy() {
    try {
      await navigator.clipboard.writeText(recoveryCode);
      setCopied("복사했습니다");
    } catch {
      setCopied("복사하지 못했습니다. 코드를 직접 골라 복사해 주세요.");
    }
  }

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (submitting) return;
    const kept = event.currentTarget.querySelector<HTMLInputElement>("[name=kept]");
    setNotKept(!kept?.checked);
    if (!kept?.checked) {
      kept?.focus();
      return;
    }

    setFailure(null);
    setSubmitting(true);
    const result = await logIn({ email, password });
    if (result.ok) return router.replace("/");
    setFailure(result);
    setSubmitting(false);
  }

  return (
    <>
      <h1 ref={title} tabIndex={-1} className={styles.title}>
        복구 코드
      </h1>
      <form method="post" noValidate className={styles.form} onSubmit={submit}>
        <p>
          비밀번호를 잊었을 때 이 코드로 다시 정할 수 있습니다. <b>지금 한 번만 보여 드립니다.</b>
        </p>
        <output aria-label="내 복구 코드" className={styles.code}>
          {recoveryCode}
        </output>
        <div className={styles.copy}>
          <Button onClick={copy}>코드 복사</Button>
          <span role="status">{copied}</span>
        </div>
        <p className={styles.note}>
          이 화면을 벗어나면 코드를 다시 볼 수 없습니다. 계정은 이미 만들어져 있어 이메일과
          비밀번호로 로그인할 수 있고, 새 복구 코드는 터미널 명령으로 받습니다.
        </p>
        <div>
          <label className={styles.check}>
            <input
              type="checkbox"
              name="kept"
              aria-invalid={notKept || undefined}
              aria-describedby={notKept ? "kept-error" : undefined}
              onChange={() => setNotKept(false)}
            />
            안전한 곳에 따로 보관했습니다
          </label>
          {notKept && (
            <p id="kept-error" className={styles.error}>
              코드를 보관한 뒤 확인란을 눌러 주세요.
            </p>
          )}
        </div>
        {failure && "problem" in failure && (
          <ConnectionAlert state={failure.problem} next="시작하기를 다시 눌러 주세요" />
        )}
        {failure && "error" in failure && (
          <Alert title="로그인하지 못했어요">
            <p>잠시 뒤 시작하기를 다시 눌러 주세요.</p>
          </Alert>
        )}
        <Button type="submit" kind="main" aria-disabled={submitting}>
          {submitting ? "들어가는 중" : "시작하기"}
        </Button>
      </form>
    </>
  );
}
