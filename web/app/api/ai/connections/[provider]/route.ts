import { forward } from "../../../../axum";

type Context = { readonly params: Promise<{ readonly provider: string }> };

/** 브라우저가 부르는, AI 하나의 연결 저장. */
export async function PUT(request: Request, { params }: Context): Promise<Response> {
  const { provider } = await params;
  return forward(request, `/ai/connections/${encodeURIComponent(provider)}`);
}
