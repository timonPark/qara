import { forwardStream } from "../../../axum";

/** 브라우저가 부르는 연결 확인. 진행 알림을 흘려보낸다. */
export function POST(request: Request): Promise<Response> {
  return forwardStream(request, "/ai/check");
}
