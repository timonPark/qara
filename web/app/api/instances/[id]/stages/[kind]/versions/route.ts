import { forward, forwardStream } from "../../../../../../axum";
import { type StageContext, stagePath } from "../../stage-path";

/** 브라우저가 부르는, 단계의 버전 목록. */
export async function GET(request: Request, context: StageContext): Promise<Response> {
  return forward(request, await stagePath(context, "versions"));
}

/** 브라우저가 부르는, 새 버전 만들기. 진행 알림을 흘려보낸다. */
export async function POST(request: Request, context: StageContext): Promise<Response> {
  return forwardStream(request, await stagePath(context, "versions"));
}
