# B16 completion review: ten bounded numeric slices

Maintainer accepted B16 and requested commit/continuation; committed as6aff384e.

Historical completion status: **10/10 complete; stopped for maintainer batch review**. No S11.
Selected legacy processor/strict preprocessing: **724→780/3173 exact (+56)**.
Ordinary declaration-driven baseline: **2504/3173 exact (78.92%), unchanged**.
R0 remains9/9 closed. No default, public selector, promotion or conformance claim.

## Slice results

| Slice | Bounded semantic family | Gain | Selected exact |
| --- | --- | --- | --- |
| [S1](b16-s1-selected-report-2026-10-26.txt) | number(relative named-child path) | +2 | 726 |
| [S2](b16-s2-selected-report-2026-10-26.txt) | Literal floor/ceiling/round | +12 | 738 |
| [S3](b16-s3-selected-report-2026-10-26.txt) | Context number()/number(.) | +3 | 741 |
| [S4](b16-s4-selected-report-2026-10-26.txt) | Named-child source floor/ceiling/round | +9 | 750 |
| [S5](b16-s5-selected-report-2026-10-26.txt) | Bounded division by zero, optional Boolean conversion | +3 | 753 |
| [S6](b16-s6-selected-report-2026-10-26.txt) | Two-integer finite +, *, div, mod | +6 | 759 |
| [S7](b16-s7-selected-report-2026-10-26.txt) | Literal integral-function equality | +12 | 771 |
| [S8](b16-s8-repaired-selected-report-2026-10-26.txt) | Boolean-number equality, eight bounded forms | +2 | 773 |
| [S9](b16-s9-selected-report-2026-10-26.txt) | Two-integer subtraction | +3 | 776 |
| [S10](b16-s10-selected-report-2026-10-26.txt) | Bounded NaN/infinity constant comparisons | +4 | 780 |

[Progress/scopes](b16-progress-2026-10-26.md) records preimplementation ceilings,
exclusions and per-slice results. The final continuation repaired C06 and gained9
cases in S8-S10: math19/20, math60/64/66, math75/76/77/78. Earlier withdrawn S8
candidate artifacts remain historical observations; only repaired S8 is counted.

## Correctness and disposition accounting

All B16 ordinary report bytes match the final ordinary report. Across the full
selected batch, initialized768→824, successful757→813, initialization failures
2402→2346 and exact724→780. These are the only changed counters. Mismatches2,
execution failures11 and expected-error credits118 remain unchanged. Every
report conserves3173 cases; no changed fixtures, comparisons or error credits.
Unsupported remains explicit. No unexplained regression or no-gain streak.

Six approved correctness repairs closed separately and counted zero slices:
[C01](b16-c01-repair-2026-10-26.md) first-node number conversion;
[C02](b16-c02-repair-2026-10-26.md) literal integral binary64;
[C03](b16-c03-repair-2026-10-26.md) source integral compatibility;
[C04](b16-c04-repair-2026-10-26.md) constant arithmetic domain;
[C05](b16-c05-repair-2026-10-26.md) remaining static bindings/comparisons;
[C06](b16-c06-repair-2026-10-26.md) Boolean-number token boundaries.
No provisional architectural/correctness blockers remain.

C06 now recognizes tokens without joining whitespace-split names. Original
ordinary witnesses reject with existing Unsupported diagnostics/provenance;
all valid forms, legal inter-token whitespace, controls and modern behavior
are pinned. This does not claim a new general syntax-error classification.
S9 preserves hyphenated child names and unbound-variable diagnostics.
S10 preserves NaN's unordered relations and signed infinities through shared
folding, bounded to i32 operands/divisionzero forms. Source arithmetic,
fractional comparison operands, nesting and broader conversions remain guarded.

## Verification and ownership

Every completed slice ran focused controls, full dual replays, repository gates
and official WASM. Final: **91 focused tests; 2442 workspace tests passed,
105 ignored**. Formatting, Clippy, docs, Markdown links, corpus inventories,
unsafe checks and wasm32-unknown-unknown build pass. The old C06 manual witness
is now a normal passing regression, not an ignored failure.

- [Final selected report](b16-s10-selected-report-2026-10-26.txt)
- [Final ordinary report](b16-s10-baseline-report-2026-10-26.txt)
- [Final source/toolchain identity](b16-s10-run-identity-2026-10-26.json)

ADR-0004 review: numeric semantics remain in existing shared numeric/runtime
owners. The private admission module contains bounded eligibility predicates,
not another evaluator. Its callers retain policy qualification. Tests stay
grouped by numeric responsibility; no crate/API/ownership/authority changes.

## Recommended next action

Approve another bounded batch after this review, starting from a fresh ranking.
Final first-refusal counts are value-of254, template250, apply-templates208,
variable166 and for-each128. These are blocker observations, not promised gains.
Compare reusable value and template/iteration fronts instead of continuing
numeric grammar solely because that code was recently changed. Pin shared
semantics before admission; retain all existing early-stop triggers.

Changes remain uncommitted. Stop at10/10 until maintainer disposition.
