import { forward } from "../../../../../../axum";
import { type StageContext, stagePath } from "../../stage-path";

/** 브라우저가 부르는, 단계 확정. */
export async function POST(request: Request, context: StageContext): Promise<Response> {
  return forward(request, await stagePath(context, "confirm"));
}
