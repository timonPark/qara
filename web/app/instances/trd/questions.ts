import { type FieldName, readField } from "../../form-fields";
import type { SelectChoice } from "../../ui/select-field";
import type { Answers } from "./trd-api";

/** 보기에서 고르는 질문. */
type Question = {
  readonly name: Extract<FieldName, "target" | "builder" | "scale" | "priority">;
  readonly label: string;
  /** 첫 보기는 답하지 않은 것이다. */
  readonly choices: readonly SelectChoice[];
};

const NOT_CHOSEN: SelectChoice = { value: "", name: "고르지 않음" };
const NOT_SURE: SelectChoice = { value: "", name: "모르겠어요" };

/** PRD 에 없어서 묻는 것들. 보기의 값은 서버의 `Answers` 와의 약속이다. */
export const QUESTIONS: readonly Question[] = [
  {
    name: "target",
    label: "무엇을 만드나요?",
    choices: [
      NOT_CHOSEN,
      { value: "web", name: "웹" },
      { value: "mobile", name: "모바일 앱" },
      { value: "both", name: "웹과 모바일 앱" },
    ],
  },
  {
    name: "builder",
    label: "누가 만드나요?",
    choices: [
      NOT_CHOSEN,
      { value: "solo", name: "혼자, AI 코딩 도구와 함께" },
      { value: "team", name: "여러 명이 함께" },
    ],
  },
  {
    name: "scale",
    label: "얼마나 많이 쓰나요?",
    choices: [
      NOT_SURE,
      { value: "small", name: "수십 명까지" },
      { value: "medium", name: "수백~수천 명" },
      { value: "large", name: "그보다 많음" },
    ],
  },
  {
    name: "priority",
    label: "무엇이 가장 중요한가요?",
    choices: [
      NOT_SURE,
      { value: "speed", name: "빨리 만들기" },
      { value: "familiarity", name: "아는 기술로 만들기" },
      { value: "maintenance", name: "관리하기 쉬움" },
      { value: "scalability", name: "사용자가 늘어도 버팀" },
      { value: "security_cost", name: "보안과 비용" },
    ],
  },
];

/** 폼에 고르고 적은 답. 비어 있으면 답하지 않은 것이다. */
export function answersIn(form: HTMLFormElement): Answers {
  const read = (name: FieldName): string | null => readField(form, name) || null;
  return {
    target: read("target"),
    builder: read("builder"),
    scale: read("scale"),
    priority: read("priority"),
    required_tech: read("required_tech"),
  };
}
