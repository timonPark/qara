import type { ReactNode } from "react";
import { WorkspaceScreen } from "../../workspace-screen";

type PageProps = { readonly params: Promise<{ readonly id: string; readonly kind: string }> };

/** 주소에 적힌 단계를 연 작업 화면. */
export default async function StagePage({ params }: PageProps): Promise<ReactNode> {
  return <WorkspaceScreen {...await params} />;
}
