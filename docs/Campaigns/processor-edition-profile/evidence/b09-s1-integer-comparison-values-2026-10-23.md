# B09-S1: signed integer comparison values

Fresh full replay at 542 selected exact; usable unique-file spans ranked 482
value-of and 128 for-each refusals. These are triage hints, not a denominator.
Unchanged boolean06/07/10/11/13 and related comparisons motivate one binary
comparison of signed i32 literals using the six XPath comparison operators.
Decimals, wider integers, mixed types, arithmetic, variables, source values and
composition remain excluded. Shared scalar lowering/evaluation is unchanged.

Focused tests cover six operators, signed zero, i32 boundaries, malformed and
excluded syntax, normal/future versions, exact/one-less result budget,
cancellation and reuse. No new evaluator, error timing or authority.

Selected **542 → 560/3,173 (+18)**; successful executions 575 → 593;
initialization failures 2,584 → 2,566. Mismatches 2, execution failures 11,
expected-error credits 118 and other dispositions unchanged. Ordinary
**2,504/3,173** independently replayed. Repository gates (2,340 workspace tests)
and official WASM build pass; no blocker.
[Selected](b09-s1-selected-report-2026-10-23.txt),
[ordinary](b09-s1-baseline-report-2026-10-23.txt),
[identity](b09-s1-run-identity-2026-10-23.json).
