import { type FormEvent, type ReactNode, useId } from "react";
import { focusField } from "../../form-fields";
import { Button } from "../../ui/button";
import { SelectField } from "../../ui/select-field";
import { TextField } from "../../ui/text-field";
import { MakeTroubleAlert } from "../making/make-trouble-alert";
import { MakingProgress } from "../making/making-progress";
import type { MakeTrouble } from "../making/use-ongoing";
import { useFocusAfterStop } from "../making/use-focus-after-stop";
import { answersIn, QUESTIONS } from "./questions";
import type { Answers } from "./trd-api";
import styles from "./trd.module.css";
import { ANALYSIS_TROUBLES } from "./trd-trouble-words";
import type { AnalysisWork } from "./use-analysis";

type QuestionFormProps = {
  readonly work: AnalysisWork;
  /** 처음에 채워 둘 답. 분석한 적이 없으면 없다. */
  readonly answers: Answers | null;
  /** 지금 분석할 수 없는 까닭. 할 수 있으면 없다. */
  readonly why: string | null;
};

/** PRD 에 없는 것을 묻는 다섯 질문과 분석을 시작하는 버튼, 분석하는 동안의 진행, 분석하지 못한 까닭. */
export function QuestionForm({ work, answers, why }: QuestionFormProps): ReactNode {
  const isOff = why !== null || work.ongoing !== null;
  async function submit(event: FormEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    const form = event.currentTarget;
    if (isOff) return;
    const end = await work.analyze(answersIn(form));
    if (end?.event === "refused" && end.data === "required-tech-too-long") focusField(form, "required_tech");
  }
  return (
    <form method="post" noValidate className={styles.form} onSubmit={(event) => void submit(event)}>
      <h3 className={styles.title}>PRD에 없는 것만 여쭤볼게요</h3>
      <p className={styles.note}>모르면 그대로 두셔도 됩니다.</p>
      <Fields answers={answers} isTechTooLong={isTechTooLong(work.trouble)} />
      <AnalyzeButton work={work} why={why} />
    </form>
  );
}

/** 적은 기술이 너무 길어 거절됐는가. 알림 대신 그 입력창 아래에 알린다. */
function isTechTooLong(trouble: MakeTrouble | null): boolean {
  return trouble?.kind === "refused" && trouble.failure === "required-tech-too-long";
}

type FieldsProps = Pick<QuestionFormProps, "answers"> & { readonly isTechTooLong: boolean };

/** 다섯 질문. */
function Fields({ answers, isTechTooLong }: FieldsProps): ReactNode {
  return (
    <div className={styles.questions}>
      {QUESTIONS.map((question) => (
        <SelectField key={question.name} {...question} defaultValue={answers?.[question.name] ?? ""} />
      ))}
      <TextField
        label="꼭 써야 하거나 익숙한 기술"
        name="required_tech"
        type="text"
        autoComplete="off"
        placeholder="예: Java, PostgreSQL. 없으면 비워 두세요"
        defaultValue={answers?.required_tech ?? ""}
        error={isTechTooLong ? "기술은 200자까지 적을 수 있습니다. 줄여 주세요." : undefined}
      />
    </div>
  );
}

/** 분석을 시작하는 버튼과, 꺼져 있을 때 할 일, 진행, 분석하지 못한 까닭. */
function AnalyzeButton({ work, why }: Omit<QuestionFormProps, "answers">): ReactNode {
  const { ongoing: making, stopAsked } = work;
  const noteId = useId();
  const button = useFocusAfterStop({ making, stopAsked });
  const state = { busy: making !== null, blockedBy: why === null ? undefined : noteId };
  return (
    <div className={styles.start}>
      <Button ref={button} kind="main" {...state} onClick={(event) => event.currentTarget.form?.requestSubmit()}>
        PRD 분석 시작
      </Button>
      {why !== null && <p id={noteId} className={styles.note}>{why}</p>}
      <AnalysisNotes work={work} />
    </div>
  );
}

/** 분석하는 중이라는 것과 멈추는 버튼, 분석하지 못한 까닭. */
function AnalysisNotes({ work }: Pick<QuestionFormProps, "work">): ReactNode {
  const { ongoing, trouble, stop } = work;
  return (
    <>
      <MakingProgress work={{ making: ongoing && {}, stop }} doing="PRD 를 분석하는 중입니다." />
      {trouble && !isTechTooLong(trouble) && <MakeTroubleAlert trouble={trouble} words={ANALYSIS_TROUBLES} />}
    </>
  );
}
