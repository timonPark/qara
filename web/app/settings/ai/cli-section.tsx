import type { ReactNode } from "react";
import { Button } from "../../ui/button";
import { FailureAlert } from "../../ui/failure-alert";
import { OutsideLink } from "../../ui/outside-link";
import { CLI_GUIDES, type CliGuide, type CliStep } from "./cli-guides";
import styles from "./cli-section.module.css";
import type { CliStatus, Provider } from "./settings";
import type { CliState } from "./use-cli-status";

const FAILURE_TEXTS = {
  title: "설치와 로그인의 상태를 읽지 못했어요",
  retry: "설치와 로그인 다시 확인을 눌러 주세요.",
} as const;

type CliSectionProps = {
  readonly provider: Provider;
  readonly state: CliState;
  readonly reread: () => void;
};

/** 구독 연결이 쓰는 CLI 가 준비됐는지와, 안 됐으면 사용자가 터미널에서 할 일. */
export function CliSection({ provider, state, reread }: CliSectionProps): ReactNode {
  const guide = CLI_GUIDES[provider];
  if (guide === undefined) return null;
  const reading = state.kind === "reading";
  return (
    <div className={styles.cli}>
      <div role="status">
        {reading && <p>{guide.name} 를 찾는 중입니다.</p>}
        {state.kind === "known" && <StatusLines name={guide.name} status={state.status} />}
      </div>
      {state.kind === "known" && <NextStep guide={guide} status={state.status} />}
      <div className={styles.actions}>
        <Button onClick={reread} busy={reading}>
          설치와 로그인 다시 확인
        </Button>
      </div>
      {state.kind === "failed" && <FailureAlert failure={state.failure} {...FAILURE_TEXTS} />}
    </div>
  );
}

type StatusLinesProps = { readonly name: string; readonly status: CliStatus };

/** 설치와 로그인의 상태. 색만으로 알리지 않게 글과 표시를 함께 쓴다. */
function StatusLines({ name, status }: StatusLinesProps): ReactNode {
  if (!status.installed) return <p className={styles.missing}>! {name} 가 설치돼 있지 않습니다.</p>;
  return (
    <>
      <p>✓ {name} 가 설치돼 있습니다.</p>
      <LoginLine loggedIn={status.logged_in} />
    </>
  );
}

/** 로그인의 상태. 알 수 없으면 알아내는 방법을 적는다. */
function LoginLine({ loggedIn }: { readonly loggedIn: boolean | null }): ReactNode {
  if (loggedIn === null) return <p>로그인했는지는 연결 확인을 눌러야 알 수 있습니다.</p>;
  if (loggedIn) return <p>✓ 구독 계정으로 로그인돼 있습니다.</p>;
  return <p className={styles.missing}>! 구독 계정으로 로그인돼 있지 않습니다.</p>;
}

type NextStepProps = { readonly guide: CliGuide; readonly status: CliStatus };

/** 준비를 마치려면 할 일. */
function NextStep({ guide, status }: NextStepProps): ReactNode {
  if (status.logged_in === false) return <Step step={guide.login} name="로그인" />;
  if (status.installed) return null;
  return (
    <Step step={guide.install} name="설치">
      <p className={styles.note}>
        설치했는데도 찾지 못하면 .env 의 {guide.pathVariable} 에 실행 파일의 경로를 넣고 서버를 다시 켜세요.
      </p>
    </Step>
  );
}

type StepProps = {
  readonly step: CliStep;
  /** 하는 일의 이름. 예: "설치" */
  readonly name: string;
  readonly children?: ReactNode;
};

/** 터미널에서 할 일 하나와 공식 문서. qara 가 대신 하지 않는다. */
function Step({ step, name, children }: StepProps): ReactNode {
  return (
    <div className={styles.step}>
      <p>터미널을 열고 아래 명령을 실행해 {name}하세요.</p>
      <code className={styles.command}>{step.command}</code>
      <p className={styles.note}>{step.note}</p>
      {children}
      <div className={styles.actions}>
        <OutsideLink href={step.url}>공식 문서에서 {name}하는 방법 보기</OutsideLink>
      </div>
    </div>
  );
}
