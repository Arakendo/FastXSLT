# B08-S1: Boolean child-path values

Fresh B08 ranking found 497 value-of and 128 for-each first refusals with usable
unique-file spans. These are triage hints, not a denominator. Unchanged
`boolean40` and `boolean41` expose `boolean(doc)` / `boolean(foo)`.

Before admission, a focused selected conditional reference pinned node-set
truth (including empty, zero and false text), missing selection and unsupported
arity/qualified/variable/function/predicate forms under versions 1/2/3.
Value admission now accepts only named relative child paths in boolean(),
reusing shared NodeExists and Boolean text-result lowering. No new evaluator,
error-timing policy, authority or default. Controls cover cancellation,
exact/one-less result budget and reuse.

Selected **527 → 529/3,173 (+2)**; executions 560 → 562; initialization failures
2,599 → 2,597. Mismatches 2, execution failures 11, expected-error credits 118
unchanged. Ordinary **2,504/3,173** independently replayed. Repository gates
(2,336 tests) and official WASM build pass. No blocker.
[Selected](b08-s1-selected-report-2026-10-23.txt),
[ordinary](b08-s1-baseline-report-2026-10-23.txt),
[identity](b08-s1-run-identity-2026-10-23.json).
