const KEY = "qara.first-answer";

/** 막 만든 인스턴스라고 적어 둔다. 작업 화면으로 넘어가면 첫 말의 답을 저절로 받는다. */
export function expectFirstAnswer(instanceId: number): void {
  sessionStorage.setItem(KEY, String(instanceId));
}

/** 막 만들고 넘어온 인스턴스인가. 읽으면 지워져, 그 뒤에 여는 화면은 저절로 AI 를 부르지 않는다. */
export function takeFirstAnswer(instanceId: number): boolean {
  const expected = sessionStorage.getItem(KEY);
  sessionStorage.removeItem(KEY);
  return expected === String(instanceId);
}
