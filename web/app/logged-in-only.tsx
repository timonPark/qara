import { redirect } from "next/navigation";
import type { ReactNode } from "react";
import { getLoginState } from "./login-state";
import { LOGIN_PATH } from "./paths";
import { UnknownLoginAlert } from "./ui/unknown-login-alert";

type LoggedInOnlyProps = {
  /** 로그인한 이메일을 받아 내용을 그린다. */
  readonly children: (email: string) => ReactNode;
  /** 로그인했는지 몰라 내용 대신 알림이 나올 때, 그 위에 보일 것. */
  readonly aboveAlert?: ReactNode;
};

/** 로그인한 사람에게만 내용을 보여 준다. 로그인하지 않았으면 로그인 화면으로 보내고, 모르면 그 자리에서 알린다. */
export async function LoggedInOnly({
  children,
  aboveAlert,
}: LoggedInOnlyProps): Promise<ReactNode> {
  const login = await getLoginState();
  if (login.kind === "logged-out") redirect(LOGIN_PATH);
  if (login.kind === "logged-in") return children(login.email);
  return (
    <>
      {aboveAlert}
      <UnknownLoginAlert problem={login.kind} />
    </>
  );
}
