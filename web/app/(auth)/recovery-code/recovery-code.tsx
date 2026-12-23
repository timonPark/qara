"use client";

import { useRouter } from "next/navigation";
import { type ReactNode, useEffect } from "react";
import type { ConnectionState } from "../../connection";
import { LOGIN_PATH } from "../../paths";
import { ConnectionAlert } from "../../ui/connection-alert";
import styles from "../auth.module.css";
import { usePendingLogin } from "../pending-login";
import { RecoveryCodeForm } from "./recovery-code-form";

/** 들고 있는 복구 코드를 보여 준다. 연결이 끊겼어도 보여 준다. 다시 볼 수 없기 때문이다. */
export function RecoveryCode({ connection }: { readonly connection: ConnectionState }): ReactNode {
  const { pending } = usePendingLogin();
  if (pending) return <RecoveryCodeForm pending={pending} />;
  if (connection === "ok") return <GoToLogin />;
  return (
    <>
      <h1 className={styles.title}>복구 코드</h1>
      <ConnectionAlert problem={connection} />
    </>
  );
}

/** 새로 고치거나 주소로 바로 열어 보여 줄 코드가 없으면 로그인 화면으로 보낸다. */
function GoToLogin(): ReactNode {
  const router = useRouter();
  useEffect(() => router.replace(LOGIN_PATH), [router]);
  return null;
}
