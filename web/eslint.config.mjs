import nextVitals from "eslint-config-next/core-web-vitals";
import nextTypescript from "eslint-config-next/typescript";

const config = [
  ...nextVitals,
  ...nextTypescript,
  // Playwright fixture 의 use() 를 React Hook 으로 잘못 보는 규칙이다.
  { files: ["e2e/**"], rules: { "react-hooks/rules-of-hooks": "off" } },
  { ignores: [".next/**", "test-results/**", "next-env.d.ts"] },
];

export default config;
