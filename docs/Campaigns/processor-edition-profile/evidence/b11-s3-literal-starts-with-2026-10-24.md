# B11-S3: two-literal starts-with

Scope was recorded in the [live register](../breadth-workflow.md) after S2
verification. Unchanged string06 and string44–50 motivate unprefixed
`starts-with()` with two quoted strings. The existing shared constant folder
and Boolean value path are reused. No source/context/variable arguments,
nested calls, conversion, collation, prefixed calls, contains/substring family
or Boolean composition was admitted.

Focused tests cover selected declarations 1.0/2.0/3.0, empty needle/haystack,
case sensitivity, Unicode scalar sequences without normalization, literal
commas/parentheses, exclusions, work limits, cancellation and recovery.
The decomposed Unicode test uses an explicit escape to satisfy Clippy without
normalizing its input. The 4,096-byte admission ceiling remains unchanged.

Conserved full replay: **585 → 593 selected exact (+8)**. Successful execution
**618 → 626**, initialized **629 → 637**, initialization failures
**2,541 → 2,533**. Other counters unchanged, including mismatches, execution
failures and expected-error credits. Ordinary **2,504 exact**, every counter
unchanged. Frontier diff removes exactly string06 and string44–50, with no new
or changed refusal. No fixture, expected output or comparison changes.

Repository gates pass: **2,357 workspace tests**, fmt, Clippy, docs/links,
conformance inventories and unsafe checks. Official WASM passes. All 230 policy
probes and 24 selected controls pass. [Selected report](b11-s3-final-selected-report-2026-10-24.txt),
[ordinary report](b11-s3-final-baseline-report-2026-10-24.txt),
[source/toolchain identity](b11-s3-final-run-identity-2026-10-24.json).

Fresh ranking leaves 431 mapped value-of refusals versus 128 for-each. Counts
are diagnostic triage, not a promised yield. B11 is **3/3**: stop for review.
