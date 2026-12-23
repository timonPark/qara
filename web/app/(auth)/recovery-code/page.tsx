import type { ReactNode } from "react";
import { getConnectionState } from "../../connection";
import { RecoveryCode } from "./recovery-code";

/** 복구 코드 화면. */
export default async function RecoveryCodePage(): Promise<ReactNode> {
  return <RecoveryCode connection={await getConnectionState()} />;
}
