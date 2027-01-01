import path from "node:path";
import type { NextConfig } from "next";

/**
 * qara 화면 안의 프레임은 qara 의 주소만 연다. 프로토타입이 자기 프레임을 바깥 주소로 옮겨 무언가를 보내지 못한다.
 * 프로토타입 문서 주소는 더 좁게 가두는 자기 헤더를 쓰므로 뺀다.
 */
const FRAMES_STAY_HOME = {
  source: "/((?!instances/[^/]+/prototype/versions/).*)",
  headers: [{ key: "content-security-policy", value: "frame-src 'self'" }],
};

/** 브라우저가 누르지 않은 링크의 주소를 미리 찾지 않는다. AI 가 쓴 문서의 링크는 눌러야만 바깥과 이어진다. */
const LINKS_WAIT = {
  source: "/(.*)",
  headers: [{ key: "x-dns-prefetch-control", value: "off" }],
};

const config: NextConfig = {
  headers: async () => [FRAMES_STAY_HOME, LINKS_WAIT],
  // web/ 밖에 있는 docs/tokens.css 를 그대로 가져오기 위해 저장소 루트까지 본다.
  turbopack: { root: path.join(import.meta.dirname, "..") },
  // 화면 구석의 개발 표시가 실제 화면을 가리지 않게 한다.
  devIndicators: false,
  // `next dev` 가 에이전트용 지시 파일(web/AGENTS.md)을 만들지 않게 한다. 규칙은 CLAUDE.md 에만 둔다.
  agentRules: false,
  experimental: { agentUpgrade: false, agentFeedback: false },
};

export default config;
