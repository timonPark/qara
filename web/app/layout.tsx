import type { Metadata } from "next";
import type { ReactNode } from "react";
import "@fontsource/ibm-plex-sans-kr/400.css";
import "@fontsource/ibm-plex-sans-kr/500.css";
import { FreshWhenRestored } from "./fresh-when-restored";
import "./globals.css";

export const metadata: Metadata = { title: "qara" };

/** 모든 화면의 바깥 틀. */
export default function RootLayout({ children }: { readonly children: ReactNode }): ReactNode {
  return (
    <html lang="ko">
      <body>
        <FreshWhenRestored>{children}</FreshWhenRestored>
      </body>
    </html>
  );
}
