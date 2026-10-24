# B11-S1: literal Boolean pairs

Fresh selected replay retained boolean20 (`'foo' and 'fop'`), boolean23
(`'1' and '0'`) and boolean27 (`0 or ''`). Admit exactly one binary `and`/`or`
over plain string/signed-i32 literals through shared scalar lowering. Exclude
composition, nested expressions, calls, dynamic operands, decimal numbers and
strings containing operators/parentheses or Boolean separator tokens.

Focused tests pin nonempty-string truth independent of numeric content, empty
strings, zero/nonzero integers, selected versions, exclusions, cancellation and
result limits. Shared short-circuit tests count two XPath operations when the
right operand is skipped versus three when evaluated. Twenty-two matching
selected-value tests pass. Clippy initially rejected a test-local import after
statements; moving it to the start corrected that gate without semantic changes.

Selected **578 → 581/3,173 (+3)**, successful executions **611 → 614**,
initialization failures **2,548 → 2,545**. Ordinary **2,504/3,173 unchanged**.
Mismatches 2, execution failures 11, expected-error credits 118 and other
dispositions unchanged. Full repository gates pass (2,350 workspace tests),
including formatting, Clippy, docs/links, conformance and unsafe checks;
official WASM passes. No blocker in S1. B11 is **1/3** complete.

[Selected report](b11-s1-selected-report-2026-10-24.txt),
[ordinary report](b11-s1-baseline-report-2026-10-24.txt),
[source/toolchain identity](b11-s1-run-identity-2026-10-24.json).
