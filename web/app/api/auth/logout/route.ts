import { forward } from "../../../axum";

/** 브라우저가 부르는 로그아웃. */
export function POST(request: Request): Promise<Response> {
  return forward(request, "/auth/logout");
}
