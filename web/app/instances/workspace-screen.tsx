import { notFound, redirect } from "next/navigation";
import type { ReactNode } from "react";
import { LoggedInOnly } from "../logged-in-only";
import { findAsVisitor } from "../login-state";
import { LOGIN_PATH } from "../paths";
import { isStageKind } from "../stages";
import { UnknownLoginAlert } from "../ui/unknown-login-alert";
import type { OpenedInstance } from "./instances";
import { Workspace } from "./workspace";
import styles from "./workspace.module.css";

/** 주소에 적힌 값. 아직 확인하지 않은 글자다. */
type Address = { readonly id: string; readonly kind?: string };

/** 인스턴스의 작업 화면. 단계를 정하지 않으면 진행 단계를 연다. */
export function WorkspaceScreen(address: Address): ReactNode {
  return (
    <main className={styles.main}>
      <LoggedInOnly>{() => <FoundWorkspace {...address} />}</LoggedInOnly>
    </main>
  );
}

/** 내 인스턴스를 찾아 보여 준다. 여섯 단계를 모두 확정했으면 디자인 단계를 연다. */
async function FoundWorkspace({ id, kind }: Address): Promise<ReactNode> {
  if (kind !== undefined && !isStageKind(kind)) notFound();
  const found = await findAsVisitor<OpenedInstance>(`/instances/${encodeURIComponent(id)}`);
  if (found.kind === "logged-out") redirect(LOGIN_PATH);
  if (found.kind === "not-found") notFound();
  if (found.kind !== "ok") return <UnknownLoginAlert problem={found.kind} />;
  const instance = found.value;
  return <Workspace instance={instance} stage={kind ?? instance.current?.kind ?? "design"} />;
}
