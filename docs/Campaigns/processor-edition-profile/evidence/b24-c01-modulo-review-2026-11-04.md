# B24-C01: legacy source-modulo numeric domain

Status: **open; early review at 2/30**. No S3 admission or runtime repair.
[Workflow](../breadth-workflow.md#live-b24-register),
[progress](b24-progress-2026-11-04.md). R0 remains 9/9; this provisional finding
is outside that historical denominator. B23 accepted, 30-slice interval active;
its correctness early-stop rule still applies.

## Reproduction and finding

Fresh full selected replay retains math79/80 at child modulo and math81/82 at
attribute modulo. Before admitting these forms, a manual ordinary legacy-entry
probe compared source-dependent remainder with the existing constant evaluator.
[Raw probe](b24-c01-modulo-preflight-2026-11-04.txt).

| Expression / source values | Expected legacy result | Observed |
| --- | --- | --- |
| fraction mod b;5.5,2 | 1.5 | Unsupported/FXRT1022 (fractional modulo) |
| a mod zero;7,0 | NaN | Unsupported/FXRT1022 (zero divisor) |
| zero mod zero;0,0 | NaN | Unsupported/FXRT1022 (zero divisor) |
| large mod b;9007199254740993,2 | 0 | **Successful wrong result 1** |
| constant 9007199254740993 mod2 | 0 | 0 |

Seven further source controls pass: signs, first-node selection, keyword-named
children, missing operands and nonnumeric source values. These passing source
controls also exercise exact/one-less operation and visit budgets, cancellation
and reuse. Eight of 12 output observations match including the constant control.
The manual oracle intentionally fails on the four unmet cases and earns no
normal test or conformance credit. It is explicitly ignored during ordinary
gates; the failing log is preserved, not rewritten to expect the defect.

This is more than an unsupported capability: the large source operand exposes
wrong successful ordinary legacy behavior. Selected admission remains guarded.
No fixture-dependent numeric restriction can make a child path generally safe,
because its source values are invocation-owned.

## Standards and ownership

[XPath 1.0 section 3.5](https://www.w3.org/TR/1999/REC-xpath-19991116/#numbers)
defines numeric operands as double-precision numbers and mod as truncating
remainder, not IEEE rounding-remainder.
[Section 4.4](https://www.w3.org/TR/1999/REC-xpath-19991116/#function-number)
requires node-set string conversion followed by nearest representable numeric
conversion. Thus 9007199254740993 first rounds to 9007199254740992 and its
remainder modulo 2 is 0. The existing constant lane independently demonstrates
that expected profile behavior within FastXSLT.

The shared source evaluator currently uses ExactRational remainder when no
division occurs. Fractional operands and zero divisors are explicit exclusions;
large integral operands preserve precision that the legacy number model does
not possess. B23-C01 deliberately selected binary64 only for expressions with
division. That approved repair is not silently broadened here.

No new semantic owner or AR/ADR is proposed. Accepted processor-edition policy
and the shared numeric owner already locate this behavior. The needed decision
is a bounded extension of the shared legacy numeric repair, not architecture.

## Recommended disposition

Approve repair of source-modulo evaluation through the existing shared numeric
traversal and private binary64 payload for legacy mode. Preserve modern exact
semantics and the current shared source conversion/first-node rules. Resolve
whole-expression composition coherently, not just the leaf modulo operation;
preserve signed zero, NaN/infinity, evaluation order and charged cancellation.
Do not widen variable lexical admission, general arithmetic grammar, selected
profile admission, public types, defaults or ownership in the repair tranche.

Required closure: convert the manual oracle to an ordinary passing test; add
attribute, extreme-number, composition and modern-control regressions; pin
exact/one-less budgets and reuse; run repository/WASM gates and both conserved
3,173 replays. Record any ordinary-baseline movement explicitly. Only afterward
scope selected child/attribute modulo breadth independently. No slice count
reset; resume from 2/30. No new promotion or conformance claim.

## Verified stop checkpoint

Normal gates pass: **2,525 workspace tests/106 ignored** (engine2481,
native22, WASM4, worker18); focused206 passed/2 ignored. The additional ignored
probe is the deliberately failing oracle above, not resolved correctness.
Formatting, Clippy warnings denied, docs/links, unsafe-surface, conformance/
provenance/inventory checks and official WASM build pass.

Both full3173 reports are unchanged from S2: selected954 and ordinary2504.
No new/changed first-refusal witness or terminal-counter movement. These corpus
results do not negate the independently reproduced numeric defect.
[Selected](b24-c01-selected-report-2026-11-04.txt),
[ordinary](b24-c01-baseline-report-2026-11-04.txt),
[source/toolchain identity](b24-c01-run-identity-2026-11-04.json).

B24 remains **2/30**, with **+1 exact** over its953 start. No S3, runtime repair,
new AR/ADR or commit/push. Source changes since S2 are only the diagnostic test;
normal admission remains unchanged. Maintainer disposition is required by the
campaign's correctness early-stop rule before continuing through this defect.

