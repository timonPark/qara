import { forward } from "../../axum";

/** 브라우저가 부르는, 새 인스턴스 만들기. */
export function POST(request: Request): Promise<Response> {
  return forward(request, "/instances");
}
