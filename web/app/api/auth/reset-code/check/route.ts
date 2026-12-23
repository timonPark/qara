import { forwardPost } from "../../../../axum";

/** 브라우저가 부르는, 메일로 받은 코드 확인. */
export function POST(request: Request): Promise<Response> {
  return forwardPost(request, "/auth/reset-code/check");
}
