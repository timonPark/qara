import { forward } from "../../../axum";

/** 브라우저가 부르는, 단계별 답변 수준 고르기. */
export function PUT(request: Request): Promise<Response> {
  return forward(request, "/ai/levels");
}
