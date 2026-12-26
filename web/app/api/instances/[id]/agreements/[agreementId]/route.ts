import { forward } from "../../../../../axum";

/** 주소에 적힌 인스턴스 번호와 합의 번호. 아직 확인하지 않은 글자다. */
type AgreementContext = {
  readonly params: Promise<{ readonly id: string; readonly agreementId: string }>;
};

/** 브라우저가 부르는, 합의를 고치거나 버리거나 되살리기. */
export async function PATCH(request: Request, { params }: AgreementContext): Promise<Response> {
  const { id, agreementId } = await params;
  const path = `/instances/${encodeURIComponent(id)}/agreements/${encodeURIComponent(agreementId)}`;
  return forward(request, path);
}
