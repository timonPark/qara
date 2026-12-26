import { forward } from "../../../../../../axum";
import { type StageContext, stagePath } from "../../stage-path";

/** 브라우저가 부르는, 단계의 합의 읽기. */
export async function GET(request: Request, context: StageContext): Promise<Response> {
  return forward(request, await stagePath(context, "agreements"));
}

/** 브라우저가 부르는, 제안을 합의로 기록하기. */
export async function POST(request: Request, context: StageContext): Promise<Response> {
  return forward(request, await stagePath(context, "agreements"));
}
