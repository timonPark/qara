import { forwardFile } from "../../../../../axum";

type DownloadContext = {
  readonly params: Promise<{ readonly id: string; readonly deliverable: string }>;
};

/** 브라우저가 부르는, 확정한 결과물의 내려받기. 주소창에 직접 넣어도 화면에 열리지 않고 파일로 받아진다. */
export async function GET(request: Request, { params }: DownloadContext): Promise<Response> {
  const { id, deliverable } = await params;
  const instance = `/instances/${encodeURIComponent(id)}`;
  return forwardFile(request, `${instance}/downloads/${encodeURIComponent(deliverable)}`);
}
