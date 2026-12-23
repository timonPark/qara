import { useRouter } from "next/navigation";
import { useState } from "react";
import type { Failure } from "../../failure";
import { chooseProvider } from "./ai-api";
import { type AiSettings, type ConnectionChange, type Provider, withChange } from "./settings";
import { useChoice } from "./use-choice";

type SettingsState = {
  readonly settings: AiSettings;
  /** 고른 AI 를 저장하는 중인가. 그동안 연결을 확인하면 앞서 고른 AI 를 부르게 된다. */
  readonly choosing: boolean;
  /** 연결할 AI 를 바꾸지 못한 이유. */
  readonly choiceFailure: Failure | null;
  /** 고른 것을 바로 보여 주고, 저장하지 못하면 되돌린다. */
  readonly choose: (provider: Provider) => Promise<void>;
  /** 저장된 연결의 이 칸들이 바뀌었다. */
  readonly changeConnection: (provider: Provider, change: ConnectionChange) => void;
};

/** 화면에 보이는 설정. 서버에 저장한 대로 따라간다. */
export function useSettings(initial: AiSettings): SettingsState {
  // 저장할 때마다 화면도 새로 받는다. 뒤로 가기로 돌아왔을 때 저장하기 전의 화면이 되살아나지 않게 한다.
  const { refresh } = useRouter();
  const [settings, setSettings] = useState(initial);
  const show = (provider: Provider): void => setSettings((now) => ({ ...now, provider }));
  const choice = useChoice({ chosen: settings.provider, show, save: chooseProvider });
  function changeConnection(provider: Provider, change: ConnectionChange): void {
    setSettings((now) => withChange(now, provider, change));
    refresh();
  }
  const { choosing, failure: choiceFailure, choose } = choice;
  return { settings, changeConnection, choosing, choiceFailure, choose };
}
