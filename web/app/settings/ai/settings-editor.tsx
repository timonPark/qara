"use client";

import type { ReactNode } from "react";
import type { Failure } from "../../failure";
import { ChoiceCards } from "../../ui/choice-cards";
import { FailureAlert } from "../../ui/failure-alert";
import { ConnectionSection } from "./connection-section";
import { LevelsSection } from "./levels-section";
import { PROVIDER_TEXTS } from "./names";
import { type AiSettings, connectionOf, methodsOf, type Provider, supportsLevel } from "./settings";
import styles from "./settings.module.css";
import { useSettings } from "./use-settings";

/** 연결할 AI 를 고르고, 그 AI 의 연결 정보를 저장하고, 되는지 확인하고, 단계별 답변 수준을 고른다. */
export function SettingsEditor({ initial }: { readonly initial: AiSettings }): ReactNode {
  const { settings, choosing, choiceFailure, choose, changeConnection } = useSettings(initial);
  const { provider } = settings;
  return (
    <div className={styles.sections}>
      <ProviderSection settings={settings} failure={choiceFailure} onChoose={choose} />
      <ConnectionSection
        key={provider}
        saved={connectionOf(settings, provider)}
        methods={methodsOf(settings, provider)}
        choosing={choosing}
        onChange={(change) => changeConnection(provider, change)}
      />
      <LevelsSection levels={settings.levels} supported={supportsLevel(settings)} />
    </div>
  );
}

type ProviderSectionProps = {
  readonly settings: AiSettings;
  /** 바꾸지 못한 이유. */
  readonly failure: Failure | null;
  readonly onChoose: (provider: Provider) => void;
};

/** 연결할 AI 고르기. 고르면 바로 저장된다. */
function ProviderSection({ settings, failure, onChoose }: ProviderSectionProps): ReactNode {
  const { available, provider: chosen } = settings;
  const legend = <h2 className={styles.heading}>연결할 AI</h2>;
  const choices = available.map(({ provider: value }) => ({ value, ...PROVIDER_TEXTS[value] }));
  const alert = { title: "AI 를 바꾸지 못했어요", retry: "다시 골라 주세요." };
  return (
    <section className={styles.section}>
      <ChoiceCards legend={legend} choices={choices} chosen={chosen} onChoose={onChoose} />
      {failure && <FailureAlert failure={failure} {...alert} />}
    </section>
  );
}
