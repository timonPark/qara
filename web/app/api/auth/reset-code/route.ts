import { forwardPost } from "../../../axum";

/** 브라우저가 부르는, 비밀번호를 초기화할 코드 보내기. */
export function POST(request: Request): Promise<Response> {
  return forwardPost(request, "/auth/reset-code");
}
