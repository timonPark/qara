import { getConnectionState } from "../../health";
import { RecoveryCode } from "./recovery-code";

export default async function RecoveryCodePage() {
  return <RecoveryCode connection={await getConnectionState()} />;
}
