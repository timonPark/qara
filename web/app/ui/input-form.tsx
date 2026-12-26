import type { ComponentProps, ReactNode, Ref } from "react";
import type { Failure } from "../failure";
import { type FieldErrors, type FieldName, focusField } from "../form-fields";
import { SubmitButton } from "./button";
import { FailureAlert } from "./failure-alert";
import styles from "./input-form.module.css";
import { TextField } from "./text-field";
import { type Send, useSubmit } from "./use-submit";

/** 폼에 놓을 입력창. 오류는 폼이 넣는다. */
export type InputField = Omit<ComponentProps<typeof TextField>, "error">;

/** 한 화면만 다르게 알리는 문제. 입력창을 오류로 표시하지 않고 초점만 옮긴다. */
export type OwnAlert = {
  readonly problem: Failure;
  readonly focus: FieldName;
  readonly alert: ReactNode;
};

type InputFormProps<FieldProblem extends string> = {
  readonly formRef?: Ref<HTMLFormElement>;
  readonly fields: readonly InputField[];
  /** 입력창을 고치면 되는 문제와 안내. 나머지 문제는 알림으로 알린다. */
  readonly errors: FieldErrors<FieldProblem>;
  /**
   * 보내고, 막혔으면 이유만 돌려준다. 초점은 폼이 옮긴다.
   * `null` 이면 잘된 것이다. `doneLabel` 이 없으면 다른 화면으로 넘어가는 중으로 보고, 보내는 중인 채로 남는다.
   */
  readonly send: Send<Failure | FieldProblem>;
  readonly submitLabel: string;
  readonly busyLabel: string;
  /** 대표 버튼은 한 화면에 하나만 둔다. 이미 있는 화면의 폼은 `plain` 으로 둔다. */
  readonly submitKind?: "main" | "plain";
  /** 보내는 버튼 옆에 놓을 것. 예: 취소 버튼 */
  readonly besideSubmit?: ReactNode;
  /** 잘된 뒤에도 이 화면에 머무는 폼이 그때 보일 글. 예: "저장했습니다." */
  readonly doneLabel?: string;
  /** 알림의 제목. 예: "가입하지 못했어요" */
  readonly failureTitle: string;
  /** 다시 해 보는 방법. 예: "가입하기를 다시 눌러 주세요." */
  readonly retry: string;
  /** 입력창 위에 보일 안내 글. */
  readonly note?: ReactNode;
  /** 처음부터 보일 문제. */
  readonly initialProblem?: FieldProblem;
  readonly ownAlert?: OwnAlert;
};

/**
 * 입력창과 보내는 버튼이 있는 폼. 막히면 고칠 입력창 아래나 알림으로 이유를 알린다.
 * 스크립트가 켜지기 전에 보내도 넣은 값이 주소에 붙지 않게 post 로 둔다.
 */
export function InputForm<FieldProblem extends string>({
  formRef,
  ...props
}: InputFormProps<FieldProblem>): ReactNode {
  const { fields, errors, note, doneLabel, initialProblem } = props;
  const options = { initialProblem, stays: doneLabel !== undefined };
  const { busy, problem, done, ...events } = useSubmit(sendThenFocus(props), options);
  return (
    <form ref={formRef} method="post" noValidate className={styles.form} {...events}>
      {note && <p className={styles.note}>{note}</p>}
      {fields.map((field) => (
        <TextField key={field.name} {...field} error={errors.messageFor(field.name, problem)} />
      ))}
      <FormButtons {...props} busy={busy} />
      {doneLabel && <p role="status">{done && doneLabel}</p>}
      <ProblemAlert {...props} problem={problem} />
    </form>
  );
}

type FormButtonsProps = Pick<
  InputFormProps<never>,
  "submitLabel" | "busyLabel" | "submitKind" | "besideSubmit"
> & { readonly busy: boolean };

/** 보내는 버튼. 옆에 놓을 것이 없으면 폼의 너비를 다 쓴다. */
function FormButtons({ submitLabel, submitKind, besideSubmit, ...waiting }: FormButtonsProps): ReactNode {
  const submit = (
    <SubmitButton kind={submitKind} {...waiting}>
      {submitLabel}
    </SubmitButton>
  );
  if (besideSubmit === undefined) return submit;
  return (
    <div className={styles.buttons}>
      {submit}
      {besideSubmit}
    </div>
  );
}

/** 보내고, 막혔으면 다시 넣을 입력창으로 초점을 옮긴다. */
function sendThenFocus<FieldProblem extends string>({
  send,
  errors,
  ownAlert,
}: InputFormProps<FieldProblem>): Send<Failure | FieldProblem> {
  return async (form) => {
    const problem = await send(form);
    if (problem === null) return null;
    if (problem === ownAlert?.problem) focusField(form, ownAlert.focus);
    else errors.focus(form, problem);
    return problem;
  };
}

type ProblemAlertProps<FieldProblem extends string> = InputFormProps<FieldProblem> & {
  readonly problem: Failure | FieldProblem | null;
};

/** 입력창을 고쳐서 풀리지 않는 문제의 알림. */
function ProblemAlert<FieldProblem extends string>({
  problem,
  errors,
  ownAlert,
  failureTitle,
  retry,
}: ProblemAlertProps<FieldProblem>): ReactNode {
  if (problem === null || errors.includes(problem)) return null;
  if (problem === ownAlert?.problem) return ownAlert.alert;
  return <FailureAlert failure={problem} title={failureTitle} retry={retry} />;
}
