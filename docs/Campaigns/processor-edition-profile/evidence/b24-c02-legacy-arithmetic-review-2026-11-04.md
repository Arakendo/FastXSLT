# B24-C02: one legacy source-arithmetic numeric domain

Status: **closed after approved repair,2026-11-04**.
[Repair record](b24-c02-repair-2026-11-04.md). Original stop evidence below is preserved. C01 remains closed; this is the
separately retained non-division/modulo path. No S5 or runtime repair here.
[Workflow](../breadth-workflow.md#live-b24-register),
[progress](b24-progress-2026-11-04.md), [C01 closure](b24-c01-repair-2026-11-04.md).
R0 remains 9/9; C02 is provisional outside its historical denominator.

## Confirmed preservation-audit results

C01 intentionally preserved exact arithmetic for legacy expressions without
division/modulo. The preservation audit tested already-admitted child +,-,*
expressions against the existing legacy constant evaluator. Every constant
control passes; both ordinary and selected source entries disagree in four
precision cases. [Raw manual oracle](b24-c02-precision-preflight-2026-11-04.txt).

| Source expression / values | Legacy constant reference | Ordinary and selected source |
| --- | --- | --- |
| large + one;9007199254740993,1 | 9007199254740992 | 9007199254740994 |
| large - one;9007199254740993,1 | 9007199254740991 | 9007199254740992 |
| large * one;9007199254740993,1 | 9007199254740992 | 9007199254740993 |
| tenth + fifth;0.1,0.2 | 0.30000000000000004 | 0.3 |
| two + three;2,3 | 5 | 5 |

Eight wrong successful outcomes across two entries, not Unsupported results or
corpus mismatches. The exact small-integer source controls also pass measured
operation/visit budgets, cancellation and reuse. The ignored manual oracle
intentionally fails; it is not a normal passing regression or conformance credit.
Original raw bytes are preserved. No expected output was weakened to fit the
exact-rational source path.

[XPath 1.0 numeric semantics](https://www.w3.org/TR/1999/REC-xpath-19991116/#numbers)
and [number conversion](https://www.w3.org/TR/1999/REC-xpath-19991116/#function-number)
require double-precision number conversion before numeric operations. Exact
rational results are therefore not interchangeable with legacy results, even
when they look shorter or more precise. The first three witnesses expose operand
rounding; the fourth exposes operation rounding.

Reproduce the diagnostic explicitly (expected exit1 until repaired):

```text
cargo test -p fastxslt --all-features b24_source_arithmetic_precision_preflight -- --ignored --nocapture
```

## Boundary and disposition requested

The approved C01 repair activates the private binary64 payload when the shared
numeric expression contains division/modulo. Other expressions retain Exact
payloads. This audit concerns that explicitly retained branch; neither S3 nor S4
added +,-,* grammar. C01's quotient/remainder regressions and modern controls
still pass; its closure is not reopened or relabeled.

Recommend **one bounded repair of the existing shared legacy binary-numeric AST's
numeric domain**, rather than independent operator patches. Legacy numeric
operands and all existing arithmetic nodes should consistently use the existing
binary64 payload; modern exact evaluation must remain unchanged. This is a
semantic correction under accepted ownership, not a new AR/ADR or evaluator.

Scope: existing admitted source/attribute operands, literals, context count/
position/size and already-admitted variable values as encountered in that shared
AST; preserve existing variable lexical restrictions. Pin unary/composition
behavior already represented there. Do not infer support for other function
owners, expand grammar, add selected admissions, change public/default/profile
claims, alter authority/ownership, or create another backend.

Removing an unnecessary mode-selection scan may change charged work. Explain
that explicitly and test actual remaining operation/visit charges at exact and
one-less boundaries; do not retain fictitious work for a prettier comparison or
skip operand evaluation/cancellation. Keep failure order, source provenance and
reuse behavior. No implicit bypass of modern exact semantics.

Closure gates: turn this red oracle into ordinary passing regressions; cover
attribute paths, first-node conversion, invalid/empty values, signed zero,
overflow/underflow, composition, modern controls and existing variable bounds.
Run repository/WASM gates and both full 3,173 profiles; record any numerical
archival disagreement independently without changing expectations. Only then
resume B24 at 4/30 with fresh frontier ranking. Do not reset the counter or
require a new profile-promotion campaign.

## Verified stop checkpoint

Normal verification passes: **2,530 tests/106 ignored**, focused210/2 ignored,
fmt, Clippy warnings denied, docs/links, unsafe-surface, provenance/conformance
and inventory checks; official WASM build passes. Clippy requested a positive
branch ordering in the diagnostic test; corrected without changing expectations
or adding suppressions, then all gates rerun.

The final manual oracle was rerun against the verified source and still fails
with the same eight wrong outcomes. [Final red oracle](b24-c02-final-oracle-2026-11-04.txt).
It is explicitly excluded from normal green-test counts; normal gate success is
not claimed to resolve C02.

Both full 3,173-case reports are unchanged from S4: selected958, ordinary2504;
no changed counters or refusal witnesses. [Selected](b24-c02-selected-report-2026-11-04.txt),
[ordinary](b24-c02-baseline-report-2026-11-04.txt),
[source/toolchain identity](b24-c02-run-identity-2026-11-04.json).

B24 is **4/30**, with **+5 exact cases** across the batch; this session completed
C01 repair and S3/S4 (+4). C01 closed, C02 open; R0 unchanged. No S5 or new
AR/ADR. All B23/B24 changes remain uncommitted; no push. No active test process.
Return for maintainer disposition before continuing through the known defect.

