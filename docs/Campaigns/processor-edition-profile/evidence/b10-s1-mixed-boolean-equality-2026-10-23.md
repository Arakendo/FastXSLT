# B10-S1: mixed Boolean equality

The unchanged selected frontier refused boolean15/16/17/18/82/83. Admit one
Boolean literal compared by `=` or `!=` with a plain string or signed-i32
literal, either operand order, using shared XPath 1.0 conversion and scalar
lowering. Exclude composition, outer negation, decimals, source operands,
numeric/string equality and operator/parenthesis-bearing strings.

Focused tests pin nonempty strings (including `'0'` and `'false'`), empty
strings, zero/nonzero integers, symmetry, declared versions 1/2/3, excluded
grammar, work/result controls, cancellation and reuse. An older negative test
for `false()=''` was updated to the still-excluded `false()=string('')`;
the initial gate failure was that obsolete expectation, not a semantic mismatch.

Selected **569 → 575/3,173 (+6)**; successful execution **602 → 608**;
initialization failures **2,557 → 2,551**. All six named witnesses leave the
first-refusal list, with no new first refusal. Mismatches 2, execution failures
11, expected-error credits 118 and other dispositions unchanged. Ordinary
**2,504/3,173 unchanged**, independently replayed.

Corrected full repository verification passes (2,345 workspace tests), including
formatting, Clippy, docs/links and conformance/unsafe checks. Official WASM
build passes. No new shared evaluator, authority, default or public contract.

[Selected report](b10-s1-selected-report-2026-10-23.txt),
[ordinary report](b10-s1-baseline-report-2026-10-23.txt),
[source/toolchain identity](b10-s1-run-identity-2026-10-23.json).
B10 is **1/3** complete; reassess the current frontier before S2.
