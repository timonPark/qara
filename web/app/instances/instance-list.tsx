import Link from "next/link";
import type { ReactNode } from "react";
import { instancePath } from "../paths";
import { STAGE_NAMES, STATE_NAMES } from "../stages";
import styles from "./instance-list.module.css";
import type { CurrentStage, ListedInstance } from "./instances";

type InstanceListProps = { readonly instances: readonly ListedInstance[] };

/** 내 인스턴스의 목록. 하나도 없으면 무엇을 하면 되는지 알린다. */
export function InstanceList({ instances }: InstanceListProps): ReactNode {
  if (instances.length === 0) return <EmptyList />;
  return (
    <ul aria-label="내 인스턴스" className={styles.list}>
      {instances.map(({ id, name, current }) => (
        <li key={id}>
          <Link href={instancePath(id)} className={styles.instance}>
            <span className={styles.name}>{name}</span>
            <span className={styles.current}>{describeCurrent(current)}</span>
          </Link>
        </li>
      ))}
    </ul>
  );
}

/** 진행 단계의 이름과 상태. */
function describeCurrent(current: CurrentStage | null): string {
  if (current === null) return "여섯 단계 모두 확정";
  return `${STAGE_NAMES[current.kind]} · ${STATE_NAMES[current.state]}`;
}

/** 인스턴스가 없을 때 할 일. */
function EmptyList(): ReactNode {
  return (
    <p className={styles.empty}>
      아직 인스턴스가 없습니다. 만들고 싶은 앱의 이름과 지금 불편한 점을 적어 새 인스턴스를 만들어
      보세요.
    </p>
  );
}
