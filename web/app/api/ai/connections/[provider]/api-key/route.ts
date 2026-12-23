import { forward } from "../../../../../axum";

type Context = { readonly params: Promise<{ readonly provider: string }> };

/** 브라우저가 부르는, 저장한 API 키 지우기. */
export async function DELETE(request: Request, { params }: Context): Promise<Response> {
  const { provider } = await params;
  return forward(request, `/ai/connections/${encodeURIComponent(provider)}/api-key`);
}
