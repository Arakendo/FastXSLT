# B11-C02: number-function folding preserves decimal text instead of double conversion

Status: **closed by approved [repair](b11-c02-repair-2026-10-24.md) and
[S2 integration](b11-s2-literal-number-2026-10-24.md)**. The reproduction and
stop below preserve the original checkpoint, when B11 was 1/3.

## Reproduction

S2's original scope included double-formatting preflight for literal `number`
arguments. After C01 closure, this ordinary version-1.0 stylesheet expression
demonstrates a separate defect:

```text
number('9007199254740993')
expected value-of output: 9007199254740992
actual value-of output:   9007199254740993
```

The input is 2^53 + 1, halfway between adjacent representable doubles; conversion
rounds to 2^53. The current path instead canonicalizes decimal digits without
performing the required double conversion. An independent in-memory Microsoft
`XslCompiledTransform` probe on .NET 10.0.13 returns **9007199254740992**.
No external resources or changed corpus fixtures are involved.

References: [XPath 1.0 number conversion](https://www.w3.org/TR/1999/REC-xpath-19991116/#function-number)
and [modern fn:number](https://www.w3.org/TR/xpath-functions-31/#func-number).
Both require numeric conversion, not preservation of arbitrary decimal text.

```powershell
cargo test -p fastxslt --all-features b11_number_profile_and_double_preflight -- --ignored
```

The witness compiles ordinary stylesheets for three controls, collecting outputs:

| Declared version / expression | Expected | Observed |
| --- | --- | --- |
| 1.0 / `number('+1')` | 1 (ordinary modern-processor control) | 1 |
| 1.0 / `number('9007199254740993')` | 9007199254740992 | 9007199254740993 |
| 3.0 / `number('+1')` | 1 | 1 |

The test first ran normally and failed the precision assertion. It is retained
as an explicitly ignored manual blocker witness; no passing credit or weakened
precision expectation. Repair must make it a normal passing regression.

## Important diagnosis correction

An initial preflight incorrectly expected NaN from the first ordinary-control
row based only on `version="1.0"`. That expectation was withdrawn: under
[ADR-0025](../../../ADR/ADR-0025-compilation-graph-scoped-processor-edition-policy.md),
local stylesheet version does not select processor identity. The ordinary
compiler remains the modern processor, not the explicit selected legacy profile.
The corrected test still fails solely on double precision, as shown above.
No claim that baseline leading-plus behavior is defective is retained.

Strict selected-legacy conversion still needs its own edition-qualified tests
before admission. It is unadmitted here; do not treat these ordinary controls as
proof of that future selected behavior or as permission for a global grammar edit.

## Owner and requested next scope

`value_expression_compiler` invokes shared `fold_number_conversion`, which uses
`evaluate_number_lexical` / `canonical_finite_decimal`. The latter normalizes
digits but does not round through a double. C01 only corrected XML whitespace;
it did not authorize rewriting the number representation or lexical policy.

Recommend a consolidated bounded number-conversion correctness repair: preserve
edition-qualified lexical rules, perform required double conversion, and use
the existing shared formatting/runtime owners. Audit affected constant/source
value/sort callers and pin precision boundaries, negative zero, invalid lexical
values/NaN, overflow/underflow classification, controls and modern regressions.
Keep general arithmetic, new parser grammar, public profiles, defaults and
unrelated numeric functions outside scope. Stop for architecture review only if
existing accepted policy/ownership cannot express the fix coherently.

Replay both full profiles with S2 still unadmitted, then resume its original
scope only after repair closure. Do not admit only the small archival numbers
to bypass this known defect. R0 stays 9/9; the new blocker is reported separately.

## Retained progress

Selected **581/3,173**, ordinary **2,504/3,173**. S1's +3 is retained; this
continuation closes C01 but adds no exact cases. B11 remains **1/3**, no-gain
streak 0; repairs are not breadth slices and do not reset review counters.
