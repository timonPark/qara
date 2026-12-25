import type { ReactNode } from "react";
import { WorkspaceScreen } from "../workspace-screen";

type PageProps = { readonly params: Promise<{ readonly id: string }> };

/** 인스턴스의 작업 화면. 진행 단계를 연다. */
export default async function InstancePage({ params }: PageProps): Promise<ReactNode> {
  return <WorkspaceScreen {...await params} />;
}
