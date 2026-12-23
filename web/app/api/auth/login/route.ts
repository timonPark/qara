import { forward } from "../../../axum";

/** 브라우저가 부르는 로그인. */
export function POST(request: Request): Promise<Response> {
  return forward(request, "/auth/login");
}
