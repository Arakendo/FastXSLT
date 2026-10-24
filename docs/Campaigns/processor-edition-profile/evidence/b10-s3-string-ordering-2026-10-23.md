# B10-S3: bounded string ordering

Fresh S2 frontier ranking retained 447 mapped value-of refusals versus 128
for-each refusals (triage, not a conformance denominator). Unchanged boolean49
refused `<xsl:value-of select="'2'>'1'"/>`. Admit ordering between two plain
string literals only, using shared XPath 1.0 numeric conversion, not lexical
ordering. Mixed numeric/string ordering, Boolean ordering, source values,
functions, chained/compound expressions and operator-bearing strings stay guarded.

Focused tests pin all four operators, numeric versus lexical order, decimal
strings, invalid numeric forms/NaN, XML S versus NBSP/em space, declared versions
1/2/3, excluded syntax, cancellation/reuse and exact/one-less result bounds.
The prior negative `'a'<'b'` is now deliberately admitted and returns false;
the guard test instead uses the still-excluded `'a'<string('b')`.

Selected **577 → 578/3,173 (+1)**, successful executions **610 → 611**,
initialization failures **2,549 → 2,548**. Mismatches 2, execution failures 11,
expected-error credits 118 and other dispositions unchanged. Ordinary remains
**2,504/3,173**. All repository gates pass (2,349 workspace tests), plus 230
policy probes, 24 selected controls and official WASM. No blocker.

[Selected](b10-s3-selected-report-2026-10-23.txt),
[ordinary](b10-s3-baseline-report-2026-10-23.txt),
[identity](b10-s3-run-identity-2026-10-23.json).
B10 is **3/3**; stop for review, do not start a fourth slice.
