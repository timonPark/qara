import type { ReactNode } from "react";
import { HOME_PATH } from "../paths";
import { ButtonLink } from "../ui/button-link";
import styles from "./not-found.module.css";

/** 없는 인스턴스나 단계, 다른 계정의 인스턴스의 주소를 열었을 때. 어느 쪽인지는 알리지 않는다. */
export default function InstanceNotFound(): ReactNode {
  return (
    <main className={styles.main}>
      <h1 className={styles.title}>찾을 수 없어요</h1>
      <p>주소가 맞는지 확인하거나, 목록에서 인스턴스를 골라 주세요.</p>
      <div className={styles.back}>
        <ButtonLink href={HOME_PATH}>목록으로</ButtonLink>
      </div>
    </main>
  );
}
