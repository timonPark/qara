import { forward } from "../../../../../../../axum";
import { stagePath } from "../../../stage-path";

type VersionContext = {
  readonly params: Promise<{ readonly id: string; readonly kind: string; readonly number: string }>;
};

/** 브라우저가 부르는, 내용까지 담긴 버전 하나. */
export async function GET(request: Request, context: VersionContext): Promise<Response> {
  const { number } = await context.params;
  return forward(request, await stagePath(context, `versions/${encodeURIComponent(number)}`));
}
