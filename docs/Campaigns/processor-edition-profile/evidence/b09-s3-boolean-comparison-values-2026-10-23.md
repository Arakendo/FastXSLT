# B09-S3: Boolean literal comparisons

Fresh S2 replay retained unchanged first refusals in boolean29/30/63/64/65.
Scope: one =/!= comparison between true()/false(), optionally inside one not().
Admission reuses shared scalar lowering/evaluation; no mixed types, ordering,
source values, variables, arbitrary nesting or general composition.

Focused tests pin equality/inequality truth, negation, normal/future declared
versions, excluded syntax, cancellation, exact/one-less result budget and reuse.
Selected **564 → 569/3,173 (+5)**, successful executions 597 → 602 and
initialization failures 2,562 → 2,557. Mismatches 2, execution failures 11,
expected-error credits 118 and other dispositions unchanged. Ordinary remains
**2,504/3,173**. All repository gates (2,344 workspace tests), 230 policy probes,
24 selected replay/control tests and official WASM pass. No blocker.

[Selected](b09-s3-selected-report-2026-10-23.txt),
[ordinary](b09-s3-baseline-report-2026-10-23.txt),
[identity](b09-s3-run-identity-2026-10-23.json).
B09 is 3/3; return for maintainer review, no fourth slice.
