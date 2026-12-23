import { redirect } from "next/navigation";
import type { ReactNode } from "react";
import { getLoginState } from "../login-state";
import { HOME_PATH } from "../paths";
import { UnknownLoginAlert } from "../ui/unknown-login-alert";

/** 로그인하지 않은 사람에게만 내용을 보여 준다. 로그인했으면 첫 화면으로 보내고, 모르면 그 자리에서 알린다. */
export async function LoggedOutOnly({
  children,
}: {
  readonly children: ReactNode;
}): Promise<ReactNode> {
  const login = await getLoginState();
  if (login.kind === "logged-in") redirect(HOME_PATH);
  return login.kind === "logged-out" ? children : <UnknownLoginAlert problem={login.kind} />;
}
