# B19 completion review — 2026-10-29

**10/10 slices complete; stop for maintainer review. No S11.**
Authority/counter: [breadth workflow](../breadth-workflow.md).
[Predeclared scopes and chronology](b19-progress-2026-10-29.md).

## Outcome

Selected legacy processor / strict preprocessing: **840 → 854 / 3,173 (+14)**.
Ordinary declaration-driven / modern-preprocessing baseline:
**2,504 / 3,173 (78.92%), unchanged**. All 12 ordinary reports (ten slices and
two repairs) are byte-identical. No per-case policy switching, expectation edits,
relaxed comparisons, defaults, public API, conformance claim or promotion.
R0 remains historical 9/9 closure.

| Slice | Bounded family / cases | Exact gain | Selected exact |
| --- | --- | --- | --- |
| S1 | Document-root comment/PI iteration; copy32/copy33 reach separate shallow-copy guards | 0 | 840 |
| S2 | Named-child addition/multiplication; math55/math57 | +2 | 842 |
| S3 | Named-child subtraction; math61 | +1 | 843 |
| S4 | Named-attribute addition/multiplication; math56/math58/math59 | +3 | 846 |
| S5 | Static nested number/string equality; math16 | +1 | 847 |
| S6 | Unary-negative child operands; math63/math65/math67 | +3 | 850 |
| S7 | Subtraction of negated attribute operands; math68/math69 | +2 | 852 |
| S8 | Bounded flat child multiplication chains; math86 | +1 | 853 |
| S9 | Document-root named descendant attributes; axes109 | +1 | 854 |
| S10 | Absolute descendant-element wildcard iteration; axes121 reaches name-equality condition | 0 | 854 |

Each completed slice links its raw reports and dirty-source/toolchain identity
from the progress record. Final [selected report](b19-s10-selected-report-2026-10-29.txt),
[ordinary report](b19-s10-baseline-report-2026-10-29.txt),
[identity](b19-s10-run-identity-2026-10-29.json).

## Correctness and dispositions

Initializations **884 → 898**, successful executions **873 → 887**;
initialization failures **2,286 → 2,272**. Exact XML matches +14. XML mismatches
stay **2**, execution failures **11**, expected-error credits **118**. Other
terminal counters are unchanged and the denominator remains 3,173.
No unexplained regression. No open provisional blocker.

Two defects were stopped, reviewed and repaired with maintainer approval:

- [C01 closure](b19-c01-repair-2026-10-29.md): shared legacy source numeric strings
  now produce and propagate NaN for invalid/empty operands, while finite exact
  arithmetic and modern conversion retain their existing explicit limits.
- [C02 closure](b19-c02-repair-2026-10-29.md): legacy nested numeric conversion
  equality respects double rounding; literal string equality stays unchanged.

Both repairs preserved the full corpus reports and were not counted as breadth
slices. Their formerly ignored witnesses are now ordinary passing regressions.
S1 and S10 close named selector blockers without exact gains; copying and the
name-equality conditional remain visibly unsupported. No-gain/no-risk-closure
streak is zero. axes123 remains blocked on separate ../.. dispatch.

## Validation and cohesion

Every slice and approved repair passed formatting, Clippy, workspace tests,
docs, unsafe-surface enforcement, inventory/provenance/link checks, full selected
and ordinary corpus replay, and official WASM build. Final focused selected suite:
**166 passed, 1 manual probe ignored**. Final workspace: **2,482 passed,
105 ignored**. Git diff whitespace check passes.

Private value operations were separated from the existing numeric traversal;
there is no second evaluator. Iteration tests moved from the growing dispatch
test unit into a private axis-iteration test module. Selected arithmetic
eligibility stays within its private owner. No runtime ownership, resource
access, compiled artifact qualification, default or host contract changed.

## Recommendation

Accept B19 and, if continuing, authorize a fresh bounded batch. Re-rank before
choosing scope. Current mapped first refusals include value-of 221, template
217, apply-templates 205, variable 168 and for-each 114; these are clues, not
promised gains. Inspect complete fixtures before proposing breadth. axes121's
name-equality conditional and axes123's parent-chain dispatch are concrete next
candidates; neither is authorized by completion of S10. Do not keep expanding
numeric syntax merely because the arithmetic code is familiar.

Work remains uncommitted, including prior B17/B18 pending changes. This review
requests continuation disposition, not promotion or a public profile decision.
