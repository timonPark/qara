import { forward } from "../../../../axum";

type Context = { readonly params: Promise<{ readonly provider: string }> };

/** 브라우저가 부르는, 구독 연결이 쓰는 CLI 의 상태. */
export async function GET(request: Request, { params }: Context): Promise<Response> {
  const { provider } = await params;
  return forward(request, `/ai/cli/${encodeURIComponent(provider)}`);
}
