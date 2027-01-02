/** 주소에 적힌 인스턴스 번호. 아직 확인하지 않은 글자다. */
export type InstanceContext = { readonly params: Promise<{ readonly id: string }> };

/** Axum 서버에서 이 인스턴스의 TRD 의 주소. */
export async function trdPath({ params }: InstanceContext): Promise<string> {
  return `/instances/${encodeURIComponent((await params).id)}/trd`;
}
