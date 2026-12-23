import { forward } from "../../../axum";

/** 브라우저가 부르는 비밀번호 초기화. */
export function POST(request: Request): Promise<Response> {
  return forward(request, "/auth/reset");
}
