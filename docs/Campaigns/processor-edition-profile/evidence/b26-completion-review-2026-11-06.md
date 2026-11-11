# B26 completion review

Date: 2026-11-06. **30/30 bounded breadth slices complete; awaiting maintainer review.**
Authority: [live register](../breadth-workflow.md#b26-completion3030-maintainer-review-required),
[ADR-0026](../../../ADR/ADR-0026-evidence-gated-profile-promotion-and-frontier-progress.md).
R0 remains9/9. No new promotion or supported-profile claim is requested.

## Outcome

- Selected legacy processor / strict preprocessing: **1039 -> 1080 /3173 exact (+41)**.
- Ordinary declaration-driven baseline: **2504 /3173 exact**, unchanged; all30
  saved ordinary reports are byte-identical.
- Selected initialized1088->1129, successful executions1077->1118,
  initialization failures2082->2041. Expected-error credits119, mismatches5 and
  execution failures11 remain unchanged; none is combined with exact coverage.
- Direct DTD frontier108->109 at S10 reflects reaching an existing harness path,
  not a DTD policy/authority change. Conserved denominator remains3173 throughout.
- C01 was discovered, held for review, explicitly approved, repaired and closed.
  No unresolved provisional blocker or unexplained corpus regression remains.

## Per-slice movement

| Slice | Bounded scope | Exact movement | Other observed movement |
| --- | --- | --- | --- |
| S1 | count(A), unqualified named child | 1039 -> 1039 | idkey13 advances from count(div) to literal key iteration |
| S2 | Literal-name/literal-value key iteration | 1039 -> 1041 | idkey13 and Microsoft Keys_PositionLastTest1 exact; copy40 advances to xsl:copy |
| S3 | Named relative paths ending text()/comment() inside count | 1041 -> 1041 | variable57/58/59 advance to source-node with-param selection |
| S4 | count(//A) and count(//*) | 1041 -> 1041 | predicate57 advances to filtered count; Microsoft Miscellaneous__84424 advances to its current()-dependent condition |
| S5 | Following-sibling numeric equality iteration | 1041 -> 1044 | predicate26/27/28 exact |
| S6 | Following-sibling numeric relational iteration | 1044 -> 1052 | predicate09 and29-35 exact |
| S7 | Four following-sibling Boolean existence forms in iteration | 1052 -> 1055 | predicate23/24/25 exact |
| S8 | One explicit named child step in iteration | 1055 -> 1057 | select15/16 exact |
| S9 | Existing bounded constant positional expressions in iteration | 1057 -> 1058 | position65 exact |
| S10 | Explicit child node-kind steps in iteration | 1058 -> 1059 | select73 exact |
| S11 | Relative named-child descendant iteration A//B | 1059 -> 1060 | select12 exact |
| S12 | Union of2..8 rooted named-descendant paths | 1060 -> 1061 | select63 exact; select61 and Microsoft Number__84684 advance to later guards |
| S13 | Two-operand literal ordered-conversion predicates in iteration | 1061 -> 1063 | predicate07/08 exact |
| S14 | Three-literal chained ordered predicates in iteration | 1063 -> 1066 | predicate10/36 and Microsoft Miscellaneous_Bug74174 exact |
| S15 | Union of2..8 named self-axis paths in dispatch | 1066 -> 1067 | select61 exact |
| S16 | Named child attribute-absence iteration | 1067 -> 1068 | predicate17 exact |
| S17 | Named child count filtered by named attribute presence | 1068 -> 1068 | predicate58 advances to equality-count guard |
| S18 | Descendant string-comparison iteration | 1068 -> 1070 | predicate21/22 exact |
| S19 | Count named-attribute literal equality | 1070 -> 1070 | predicate58 advances to length equality |
| S20 | Count attribute length equality | 1070 -> 1070 | predicate58 advances to attribute inequality |
| S21 | Count named-attribute literal inequality | 1070 -> 1070 | predicate58 advances to length relation |
| S22 | Count forward attribute length relation | 1070 -> 1070 | predicate58 advances to negation |
| S23 | One negation of bounded attribute predicates inside count | 1070 -> 1071 | predicate58 exact |
| S24 | Named child plus integer | 1071 -> 1072 | select21 exact |
| S25 | Wildcard child plus integer | 1072 -> 1073 | select22 exact |
| S26 | Named attribute minus integer | 1073 -> 1075 | select23/24 exact |
| S27 | Wildcard attribute minus integer | 1075 -> 1076 | select26 exact |
| S28 | Integer minus named/wildcard child | 1076 -> 1078 | select33/34 exact |
| S29 | Integer divided by named/wildcard child | 1078 -> 1079 | select35 exact |
| S30 | Named child times grouped child/integer difference | 1079 -> 1080 | select29 exact |


Detailed case/guard and verification history:
[S1-S17](b26-progress-2026-11-05.md),
[S18-S24](b26-continuation-2026-11-06.md),
[S25-S30](b26-final-slices-2026-11-06.md).
Zero-gain slices closed named first-refusal guards; none widened an adjacent
family without a new declared scope. Original fixtures/comparison rules stayed
unchanged. Newly exact cases were initialization refusals before their admission;
there are no new error credits used to inflate the exact numerator.

## Controls and implementation review

[C01 repair](b26-c01-repair-2026-11-06.md) routes descendant string extraction
through the invocation control rather than an unbounded accessor. Matching and
nonmatching witnesses cover zero/exact/one-less budgets, mid-execution cancellation,
no partial result and safe reuse. The repair changed enforced accounting but
produced no corpus-counter/refusal changes in either profile.

Later slices reuse the same shared compiler/runtime. Arithmetic tests cover
missing/invalid source conversion, first-node selection, keyword-looking and
hyphenated names, signed zero and nonfinite results. No evaluator, resource
access, ownership, public selector, ABI/wire contract or default was introduced.

Explained test/guard corrections were retained in the record: S24 replaced an
obsolete Unsupported witness with an excluded compound path; S28 corrected a
hyphenated-name test expectation; S30 corrected its new lexical grouping guard.
All final gates were rerun. These do not conceal unexplained corpus regressions.

ADR-0004 review extracted recent node/literal arithmetic tests into a private
subject module. Shared helpers remain in the parent; no production-layer coupling
was added. The value-admission unit remains a cohesive private lexical owner
below2000 lines; inspect it again before further substantial growth.

## Verification

Every completed slice passed focused tests, the required repository gate set,
both conserved3173-case replays and the official wasm32-unknown-unknown build.
Final focused suite: **303 passed /1 ignored**. Workspace: **2628 passed /105 ignored**.
Formatting, Clippy, documentation, Markdown links and pinned corpus checks pass.
All478 captured source/script/catalog identities match the final working sources.

- [Final selected report](b26-s30-selected-report-2026-11-06.txt)
- [Final ordinary report](b26-s30-baseline-report-2026-11-06.txt)
- [Final identity](b26-s30-run-identity-2026-11-06.json)

## Recommended disposition and handoff

Recommend accepting B26 and authorizing another bounded batch under the existing
thirty-slice interval and early-stop rules. Re-rank the final frontier first;
select30's (* - 4)** is a concrete candidate, not automatic authorization for
general nested arithmetic. Retain construction/ownership/security review triggers.
No new AR/ADR is needed for continuation within the accepted boundaries.

**Stop here for maintainer review. B27 has not started.** No process remains
active. Checkpoint64349c38 contains S1-S17 and the C01 finding; the approved repair
and S18-S30 changes remain uncommitted. This review authorizes no public/default
change, conformance claim or profile promotion.

Maintainer disposition2026-11-06: accepted; commit and continued bounded work authorized. B27 register carries the thirty-slice interval.
