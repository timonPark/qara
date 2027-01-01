import { forward, forwardStream } from "../../../../../../axum";
import { type StageContext, stagePath } from "../../stage-path";

/** 브라우저가 부르는, 만들고 있는 것을 이어서 보기. 진행 알림을 흘려보낸다. */
export async function GET(request: Request, context: StageContext): Promise<Response> {
  return forwardStream(request, await stagePath(context, "making"));
}

/** 브라우저가 부르는, 만들기 멈추기. */
export async function DELETE(request: Request, context: StageContext): Promise<Response> {
  return forward(request, await stagePath(context, "making"));
}
