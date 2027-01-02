/** 폼에 있는 입력창의 이름. */
export type FieldName =
  | "email"
  | "password"
  | "confirm"
  | "code"
  | "api_key"
  | "model"
  | "name"
  | "first_message"
  | "agreement"
  | "target"
  | "builder"
  | "scale"
  | "priority"
  | "required_tech";

/** 입력창에 넣은 값. */
export function readField(form: HTMLFormElement, name: FieldName): string {
  return String(new FormData(form).get(name) ?? "");
}

/** 이 이름의 입력창을 비운다. */
export function clearField(form: HTMLFormElement, name: FieldName): void {
  const field = form.querySelector<HTMLInputElement>(`[name=${name}]`);
  if (field) field.value = "";
}

/** 이 이름의 입력창으로 초점을 옮긴다. */
export function focusField(form: HTMLFormElement, name: FieldName): void {
  form.querySelector<HTMLElement>(`[name=${name}]`)?.focus();
}

/** 어느 입력창을 어떻게 고치면 되는지. */
export type FieldError = { readonly name: FieldName; readonly message: string };

/** 한 화면에서 입력창을 고치면 풀리는 문제들. 나머지 문제는 알림으로 알린다. */
export class FieldErrors<Problem extends string> {
  constructor(private readonly errors: Readonly<Record<Problem, FieldError>>) {}

  /** 입력창을 고치면 되는 문제인가. */
  includes(problem: string): problem is Problem {
    return problem in this.errors;
  }

  /** 이 입력창 아래에 보일 글. */
  messageFor(name: FieldName, problem: string | null): string | undefined {
    if (problem === null || !this.includes(problem)) return undefined;
    const error = this.errors[problem];
    return error.name === name ? error.message : undefined;
  }

  /** 고칠 입력창이 있으면 초점을 옮긴다. */
  focus(form: HTMLFormElement, problem: string): void {
    if (this.includes(problem)) focusField(form, this.errors[problem].name);
  }
}
