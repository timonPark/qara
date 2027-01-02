import { type ReactNode, type RefObject, useEffect, useId, useRef } from "react";
import styles from "./trd.module.css";
import type { Analysis, Composition, Technology, TrdOption } from "./trd-api";

type OptionCardsProps = {
  readonly analysis: Analysis;
  /** 이 화면에서 방금 분석해 보이는 것인가. */
  readonly isMadeHere: boolean;
};

/** 추천하는 안 3종의 카드. 미리 골라 두지 않는다. */
export function OptionCards({ analysis, isMadeHere }: OptionCardsProps): ReactNode {
  const group = useId();
  const title = useFocusWhenMade(isMadeHere);
  return (
    <fieldset className={styles.cards}>
      <legend className={styles.legend}>
        <h3 ref={title} tabIndex={-1} className={styles.title}>추천하는 TRD 3종</h3>
      </legend>
      <p className={styles.note}>PRD 버전 {analysis.prd_version} 기준입니다.</p>
      {analysis.options.map((option) => (
        <OptionCard key={option.position} option={option} group={group} />
      ))}
    </fieldset>
  );
}

/** 분석이 끝나면 누른 버튼이 사라지므로, 잃은 초점을 카드들의 제목이 받는다. 그사이 다른 곳을 쓰고 있으면 빼앗지 않는다. */
function useFocusWhenMade(isMadeHere: boolean): RefObject<HTMLHeadingElement | null> {
  const title = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    if (isMadeHere && document.activeElement === document.body) title.current?.focus();
  }, [isMadeHere]);
  return title;
}

type OptionCardProps = {
  readonly option: TrdOption;
  /** 하나만 골라지는 묶음의 이름. */
  readonly group: string;
};

/** 카드 하나. 고른 것은 바탕과 체크로 함께 알린다. */
function OptionCard({ option, group }: OptionCardProps): ReactNode {
  const [nameId, rowsId] = [useId(), useId()];
  return (
    <label className={styles.card}>
      <input type="radio" name={group} className={styles.radio} aria-labelledby={nameId} aria-describedby={rowsId} />
      <span id={nameId} className={styles.name}>{option.name}</span>
      <span id={rowsId} className={styles.rows}>
        {rowsOf(option.composition).map(([seat, technologies]) => (
          <span key={seat} className={styles.row}>
            <span className={styles.seat}>{seat}</span>
            <span>{technologies}</span>
          </span>
        ))}
      </span>
    </label>
  );
}

/** 카드에 보일 자리와 그 자리의 기술. 비어 있는 자리는 빼되, 서버는 따로 두지 않는다고 알린다. */
function rowsOf(composition: Composition): readonly (readonly [seat: string, technologies: string])[] {
  const { screen, mobile, server, base_storage, extra_storages, others } = composition;
  const extras = extra_storages.map((storage) => `${nameOf(storage)}: ${storage.reason}`);
  const rows = [
    ["화면", screen ? nameOf(screen) : ""],
    ["모바일", mobile.map(nameOf).join(", ")],
    ["서버", server.map(nameOf).join(", ") || "따로 두지 않음"],
    ["기본 저장소", nameOf(base_storage)],
    ["추가 저장소", extras.join("\n")],
    ["그 밖의 기술", others.map(nameOf).join(", ")],
  ] as const;
  return rows.filter(([, technologies]) => technologies !== "");
}

/** 기술의 이름. 사용자가 적은 것이면 그렇다고 함께 적는다. */
function nameOf({ name, from_user }: Technology): string {
  return from_user ? `${name} (직접 적은 기술)` : name;
}
