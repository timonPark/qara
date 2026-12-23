import nextVitals from "eslint-config-next/core-web-vitals";
import nextTypescript from "eslint-config-next/typescript";

const config = [
  ...nextVitals,
  ...nextTypescript,
  // docs/coding-rules.md 의 "함수 20줄 이하"와 "타입 명시"
  {
    files: ["**/*.ts", "**/*.tsx"],
    rules: {
      "max-lines-per-function": ["error", { max: 20, skipBlankLines: true, skipComments: true }],
      "@typescript-eslint/explicit-function-return-type": ["error", { allowExpressions: true }],
      "@typescript-eslint/no-explicit-any": "error",
      "prefer-const": "error",
    },
  },
  // Playwright fixture 의 use() 를 React Hook 으로 잘못 보는 규칙이다.
  { files: ["e2e/**"], rules: { "react-hooks/rules-of-hooks": "off" } },
  { ignores: [".next/**", "test-results/**", "next-env.d.ts"] },
];

export default config;
