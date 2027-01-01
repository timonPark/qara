import type { ReactNode } from "react";
import ReactMarkdown, { type Components, type Options } from "react-markdown";
import remarkGfm from "remark-gfm";
import styles from "./markdown.module.css";

/** 마크다운에 더하는 문법. 표를 읽는다. */
const PLUGINS: Options["remarkPlugins"] = [remarkGfm];

/** 눌러도 되는 주소인가. 스크립트를 돌리거나 qara 안으로 가는 주소는 아니다. */
function isWebAddress(address: string | undefined): address is string {
  return address !== undefined && /^https?:\/\//i.test(address);
}

/**
 * 마크다운의 요소마다 그리는 방법. 제목은 화면의 제목(h1, h2) 아래로 내린다.
 * 그림은 바깥으로 요청을 보내므로 불러오지 않고 설명만 적는다.
 */
const COMPONENTS: Components = {
  h1: ({ children }) => <h3>{children}</h3>,
  h2: ({ children }) => <h4>{children}</h4>,
  h3: ({ children }) => <h5>{children}</h5>,
  h4: ({ children }) => <h6>{children}</h6>,
  h5: ({ children }) => <h6>{children}</h6>,
  img: ({ alt }) => <span>{alt}</span>,
  a: ({ href, children }) =>
    isWebAddress(href) ? <a href={href} target="_blank" rel="noreferrer">{children}</a> : children,
  table: ({ children }) => <div className={styles.table}><table>{children}</table></div>,
};

/**
 * AI 가 쓴 마크다운을 그린다. 안에 든 HTML 태그는 실행하지 않고 글자로 보인다.
 * 첫 줄이 제목이고 그다음이 문단이면, 그 문단을 결론으로 크게 보인다.
 */
export function Markdown({ text }: { readonly text: string }): ReactNode {
  return (
    <div className={styles.markdown}>
      <ReactMarkdown remarkPlugins={PLUGINS} components={COMPONENTS}>
        {text}
      </ReactMarkdown>
    </div>
  );
}
