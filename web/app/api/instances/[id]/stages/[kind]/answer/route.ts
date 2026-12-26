import { forwardStream } from "../../../../../../axum";
import { type StageContext, stagePath } from "../../stage-path";

/** 브라우저가 부르는, 마지막 말의 답 받기. 진행 알림을 흘려보낸다. */
export async function POST(request: Request, context: StageContext): Promise<Response> {
  return forwardStream(request, await stagePath(context, "answer"));
}
