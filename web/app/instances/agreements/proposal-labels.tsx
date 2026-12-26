import type { ReactNode } from "react";
import { FailureAlert } from "../../ui/failure-alert";
import type { Proposal } from "./agreements-api";
import { useStageAgreements } from "./agreements-frame";
import styles from "./agreements.module.css";
import { Mark } from "./mark";
import { isAgreed, type StageAgreements } from "./use-agreements";
import { useSave } from "./use-save";

type ProposalLabelsProps = { readonly proposals: readonly Proposal[] };

/** 한 말에 든 제안들의 이름표. 합의가 생기지 않는 단계에서는 보이지 않는다. */
export function ProposalLabels({ proposals }: ProposalLabelsProps): ReactNode {
  const agreements = useStageAgreements();
  if (agreements === null || proposals.length === 0) return null;
  return (
    <div role="group" aria-label="AI 의 제안" className={styles.labels}>
      {proposals.map((proposal) => (
        <ProposalLabel key={proposal.origin.proposal_no} {...{ proposal, agreements }} />
      ))}
    </div>
  );
}

type ProposalLabelProps = { readonly proposal: Proposal; readonly agreements: StageAgreements };

/** 이름표가 하지 못한 일과 다시 하는 방법. */
const UNRECORDED = { title: "합의로 기록하지 못했어요", retry: "제안을 다시 눌러 주세요." };

/**
 * 제안 하나의 이름표. 누르면 합의가 된다. 이미 합의한 것은 눌러도 바뀌지 않는다.
 * 저장을 기다리지 않고 먼저 합의로 보여 주고, 저장하지 못하면 되돌린다.
 */
function ProposalLabel({ proposal, agreements }: ProposalLabelProps): ReactNode {
  const { busy, failure, run } = useSave();
  const agreed = busy || isAgreed(agreements.all, proposal);
  const pick = (): unknown => run(() => agreements.record(proposal.origin));
  return (
    <>
      <button
        type="button"
        className={agreed ? styles.agreed : styles.proposed}
        aria-disabled={agreed}
        onClick={agreed ? undefined : pick}
      >
        <Mark agreed={agreed} />
        {proposal.text}
      </button>
      {failure && <FailureAlert failure={failure} {...UNRECORDED} />}
    </>
  );
}
