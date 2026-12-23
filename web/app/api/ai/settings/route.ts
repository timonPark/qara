import { forward } from "../../../axum";

/** 브라우저가 부르는, 연결할 AI 고르기. */
export function PUT(request: Request): Promise<Response> {
  return forward(request, "/ai/settings");
}
