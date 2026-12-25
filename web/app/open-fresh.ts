/**
 * 화면을 서버에서 새로 받아 연다. 로그인이나 로그아웃처럼 볼 수 있는 화면이 달라지는 때에 쓴다.
 * 화면 안의 이동은 앞서 본 화면을 브라우저 메모리에 남겨, 뒤로 가기에서 그대로 되살린다.
 */
export function openFresh(path: string): void {
  window.location.replace(path);
}

/** 새로 받아 열되 지금 화면을 방문 기록에 남긴다. 뒤로 가면 지금 화면도 바뀐 것이 보이게 새로 받는다. */
export function openNext(path: string): void {
  window.location.assign(path);
}
