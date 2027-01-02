import { forwardStream } from "../../../../../axum";
import { type InstanceContext, trdPath } from "../trd-path";

/** 브라우저가 부르는, PRD 분석 시작. 진행 알림을 흘려보낸다. */
export async function POST(request: Request, context: InstanceContext): Promise<Response> {
  return forwardStream(request, `${await trdPath(context)}/analyses`);
}
