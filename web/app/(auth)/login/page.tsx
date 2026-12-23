import { getConnectionState } from "../../health";
import { ButtonLink } from "../../ui/button";
import { ConnectionAlert } from "../../ui/connection-alert";
import styles from "../auth.module.css";

// 이메일과 비밀번호로 로그인하는 입력창은 로그인 이슈(#9)가 더한다.
export default async function LoginPage() {
  const connection = await getConnectionState();
  return (
    <>
      <h1 className={styles.title}>로그인</h1>
      {connection === "ok" ? (
        <ButtonLink href="/signup" kind="main">
          회원가입
        </ButtonLink>
      ) : (
        <ConnectionAlert state={connection} />
      )}
    </>
  );
}
