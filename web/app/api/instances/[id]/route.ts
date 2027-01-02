import { forward } from "../../../axum";

type InstanceContext = { readonly params: Promise<{ readonly id: string }> };

/** 브라우저가 부르는, 인스턴스와 여섯 단계의 상태 읽기. */
export async function GET(request: Request, { params }: InstanceContext): Promise<Response> {
  return forward(request, `/instances/${encodeURIComponent((await params).id)}`);
}
