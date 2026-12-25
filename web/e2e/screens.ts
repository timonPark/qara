/** 화면 하나의 주소와, 누구에게 보여 주는 화면인가. */
type Screen = { readonly path: string; readonly visitor: "logged-in" | "logged-out" };

/** 모든 화면. `docs/qara-TRD.md` 의 "화면" 표와 같다. 화면마다 함께 지키는 규칙의 테스트가 이것을 돈다. */
export const SCREENS: readonly Screen[] = [
  { path: "/", visitor: "logged-in" },
  { path: "/instances/1", visitor: "logged-in" },
  { path: "/instances/1/problem", visitor: "logged-in" },
  { path: "/settings/ai", visitor: "logged-in" },
  { path: "/login", visitor: "logged-out" },
  { path: "/signup", visitor: "logged-out" },
  { path: "/reset-password", visitor: "logged-out" },
];
