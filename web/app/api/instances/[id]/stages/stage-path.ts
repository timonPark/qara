/** 주소에 적힌 인스턴스 번호와 단계 종류. 아직 확인하지 않은 글자다. */
export type StageContext = {
  readonly params: Promise<{ readonly id: string; readonly kind: string }>;
};

/** Axum 서버에서 이 단계의 대화에 딸린 주소. */
export async function stagePath({ params }: StageContext, last: string): Promise<string> {
  const { id, kind } = await params;
  return `/instances/${encodeURIComponent(id)}/stages/${encodeURIComponent(kind)}/${last}`;
}
