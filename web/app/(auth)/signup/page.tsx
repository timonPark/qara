import { getConnectionState } from "../../health";
import { ConnectionAlert } from "../../ui/connection-alert";
import styles from "../auth.module.css";
import { SignupForm } from "./signup-form";

export default async function SignupPage() {
  const connection = await getConnectionState();
  return (
    <>
      <h1 className={styles.title}>회원가입</h1>
      {connection === "ok" ? <SignupForm /> : <ConnectionAlert state={connection} />}
    </>
  );
}
