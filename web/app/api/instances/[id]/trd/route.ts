import { forward } from "../../../../axum";
import { type InstanceContext, trdPath } from "./trd-path";

/** 브라우저가 부르는, 지금의 분석 읽기. */
export async function GET(request: Request, context: InstanceContext): Promise<Response> {
  return forward(request, await trdPath(context));
}
