import { type ReactNode, useState } from "react";
import type { Failure } from "../../failure";
import { ChoiceCards } from "../../ui/choice-cards";
import { FailureAlert } from "../../ui/failure-alert";
import { saveLevels } from "./ai-api";
import { LEVEL_STAGE_NAMES, LEVEL_TEXTS } from "./names";
import type { Level, Levels, LevelStage } from "./settings";
import styles from "./settings.module.css";
import { useChoice } from "./use-choice";

const STAGES = Object.keys(LEVEL_STAGE_NAMES) as readonly LevelStage[];

const CHOICES = (Object.keys(LEVEL_TEXTS) as readonly Level[]).map((value) => ({
  value,
  ...LEVEL_TEXTS[value],
}));

type LevelsSectionProps = {
  readonly levels: Levels;
  /** 지금 연결에서 답변 수준이 통하는가. */
  readonly supported: boolean;
};

/** 단계마다 답변 수준 고르기. 통하지 않는 연결이어도 고를 수 있다. 연결을 바꾸면 그대로 쓰인다. */
export function LevelsSection({ levels, supported }: LevelsSectionProps): ReactNode {
  return (
    <section className={styles.section}>
      <h2 className={styles.heading}>단계별 답변 수준</h2>
      <p className={styles.note}>깊게를 고르면 더 꼼꼼하지만 시간과 사용량이 늘어납니다.</p>
      {!supported && (
        <p className={styles.unsupported}>
          지금 연결에서는 답변 수준이 통하지 않습니다. 어느 쪽을 골라도 AI 에 같은 요청을 보냅니다.
        </p>
      )}
      {STAGES.map((stage) => (
        <LevelChoice key={stage} stage={stage} saved={levels[stage]} />
      ))}
    </section>
  );
}

type LevelChoiceProps = { readonly stage: LevelStage; readonly saved: Level };

/** 한 단계의 답변 수준. 고르면 그 단계만 바로 저장된다. */
function LevelChoice({ stage, saved }: LevelChoiceProps): ReactNode {
  const [chosen, show] = useState(saved);
  const save = (level: Level): Promise<Failure | null> => saveLevels({ [stage]: level });
  const { failure, choose } = useChoice({ chosen, show, save });
  const legend = LEVEL_STAGE_NAMES[stage];
  const alert = { title: `${legend}의 답변 수준을 바꾸지 못했어요`, retry: "다시 골라 주세요." };
  return (
    <div>
      <ChoiceCards inRow {...{ legend, chosen }} choices={CHOICES} onChoose={choose} />
      {failure && <FailureAlert failure={failure} {...alert} />}
    </div>
  );
}
