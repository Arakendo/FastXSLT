# B11-C01: number-function conversion accepts non-XML whitespace

Status: **closed after maintainer-approved repair**; [closure evidence](b11-c01-repair-2026-10-24.md).
Original stop and failed witness below are historical. R0's denominator is unchanged.

## Scope and witness

Fresh S1 replay still refuses math12 `number(2)`, math13 `number('3')`, math14
`number('')`, math15 `number('abc')`. S2 declared literal-argument number-function
integration and conversion preflight before admission. That preflight fails:

```text
Expression: number('\u{00A0}1\u{00A0}') (actual NBSP characters)
Expected: NaN
Shared fold_number_conversion: Some("1")
Ordinary compilation, declared 1.0: "1"
Ordinary compilation, declared 3.0: "1"
```

XML character references `&#xA0;` preserve those characters in the stylesheet
argument. NBSP is not XML S and is not permitted as surrounding numeric
whitespace by either edition's conversion rules. See
[XPath 1.0 number conversion](https://www.w3.org/TR/1999/REC-xpath-19991116/#function-number),
[modern number conversion](https://www.w3.org/TR/xpath-functions-31/#func-number)
and [XML S](https://www.w3.org/TR/REC-xml/#NT-S).
An independent in-memory `XslCompiledTransform` probe on .NET 10.0.13 returns
**NaN** for this same version-1.0 witness. No external acquisition is involved.

```powershell
cargo test -p fastxslt --all-features b11_number_function_whitespace_preflight -- --ignored
```

The correct assertion expects `(Some("NaN"), ["NaN", "NaN"])` and currently
fails with `(Some("1"), ["1", "1"])`. It first failed as a normal test and is
retained explicitly ignored as a manual blocker witness, not a passing test or
conformance credit. Repair must restore it as a normal passing regression.

## Distinction from B10-C01

B10-C01 repaired `constant_boolean_experiment`'s comparison conversion and its
direct value/predicate callers. That repair remains valid and tested.
`number(...)` is folded earlier through the separate
`constant_numeric_experiment::fold_number_conversion` → `evaluate_number_lexical`
path. The latter uses Unicode `trim()`, so this path has the same defect class
in a different owner. The B10 repair did not claim to replace every numeric
conversion helper or make global token changes.

Recommend a bounded repair of string-to-number whitespace handling in this
owner, with caller audit and regressions for XML S, non-XML whitespace, valid
numeric strings, NaN, unchanged numeric operands, and both existing edition
paths. Do not fix this by restricting admission to the flattering corpus strings.
Keep other edition-sensitive lexical rules explicit rather than assuming that
making one helper stricter globally is always correct. A supplementary Microsoft
probe of `number('+1')` returned `1`; that observation is not used as the oracle
for XPath 1.0's full numeric grammar or as authorization to broaden this repair.

No architectural owner/public API/default change is proposed. Existing accepted
policy/compatibility context should own any necessary edition distinction;
return for architectural review if the caller audit proves otherwise.

## Retained checkpoint

[S1](b11-s1-literal-boolean-pairs-2026-10-24.md) is complete and verified:
selected **578 → 581/3,173 (+3)**, ordinary **2,504 unchanged**. S2 remains
unadmitted, S3 not started. No fixture, accounting, comparison or diagnostic
relaxation. Request maintainer disposition before repair or further breadth.
