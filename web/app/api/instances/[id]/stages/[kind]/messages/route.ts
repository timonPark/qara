import { forward, forwardStream } from "../../../../../../axum";
import { type StageContext, stagePath } from "../../stage-path";

/** 브라우저가 부르는, 단계의 대화 읽기. */
export async function GET(request: Request, context: StageContext): Promise<Response> {
  return forward(request, await stagePath(context, "messages"));
}

/** 브라우저가 부르는, 단계에서 말 보내기. 진행 알림을 흘려보낸다. */
export async function POST(request: Request, context: StageContext): Promise<Response> {
  return forwardStream(request, await stagePath(context, "messages"));
}
