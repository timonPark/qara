import { forward } from "../../../axum";

/** 브라우저가 부르는 가입. */
export function POST(request: Request): Promise<Response> {
  return forward(request, "/auth/signup");
}
