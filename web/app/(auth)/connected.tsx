import type { ReactNode } from "react";
import { getConnectionState } from "../connection";
import { ConnectionAlert } from "../ui/connection-alert";

/** 서버와 DB 에 연결됐을 때만 내용을 보여 준다. 아니면 그 자리에서 할 일을 알린다. */
export async function Connected({ children }: { readonly children: ReactNode }): Promise<ReactNode> {
  const connection = await getConnectionState();
  return connection === "ok" ? children : <ConnectionAlert problem={connection} />;
}
