"use client";

import { type ReactNode, useEffect, useState } from "react";
import { flushSync } from "react-dom";

/** 브라우저가 화면을 얼려 두기 바로 전에 비우고, 되살리면 서버에서 새로 받는다. */
function emptyWhileFrozen(empty: () => void): () => void {
  const onHide = ({ persisted }: PageTransitionEvent): void => {
    if (persisted) flushSync(empty);
  };
  const onShow = ({ persisted }: PageTransitionEvent): void => {
    if (persisted) window.location.reload();
  };
  window.addEventListener("pagehide", onHide);
  window.addEventListener("pageshow", onShow);
  return () => {
    window.removeEventListener("pagehide", onHide);
    window.removeEventListener("pageshow", onShow);
  };
}

/**
 * 브라우저가 얼려 두었다가 뒤로 가기에서 되살린 화면을 그대로 보여 주지 않는다.
 * 그사이 로그아웃했을 수 있어서다. 가장 바깥 틀에 두어 모든 화면에 걸린다.
 */
export function FreshWhenRestored({ children }: { readonly children: ReactNode }): ReactNode {
  const [frozen, setFrozen] = useState(false);
  useEffect(() => emptyWhileFrozen(() => setFrozen(true)), []);
  return frozen ? null : children;
}
