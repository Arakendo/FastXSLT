# B10-S2: numeric/string equality after conversion repair

The original predeclared S2 scope resumed only after [C01 closure](b10-c01-repair-2026-10-23.md).
Unchanged boolean14 and boolean81 require equality of a numeric literal and a
numeric-looking string. Admit `=`/`!=` between one signed-i32 and one plain string,
either order, through shared legacy conversion. No arithmetic, functions, source
values, decimal numeric operands, ordered comparisons or composition.

Focused integration tests exercise XML S, NBSP/em space, valid decimal strings,
invalid lexical forms/NaN, empty strings, symmetric operands, declared versions,
unsupported adjacent grammar, exact/one-less result controls, cancellation and
fresh reuse. The former numeric/string negative guards now use decimal numeric
operands, which remain excluded. Twenty matching value tests pass.

Selected **575 → 577/3,173 (+2)**; successful executions **608 → 610**;
initialization failures **2,551 → 2,549**. Mismatches 2, execution failures 11,
expected-error credits 118 and other dispositions unchanged. Ordinary remains
**2,504/3,173**. Full repository gates pass (2,348 workspace tests), as does
official WASM. No blocker or new semantic owner.

[Selected](b10-s2-selected-report-2026-10-23.txt),
[ordinary](b10-s2-baseline-report-2026-10-23.txt),
[identity](b10-s2-run-identity-2026-10-23.json).
B10 is **2/3**; only one remaining slice before mandatory review.
