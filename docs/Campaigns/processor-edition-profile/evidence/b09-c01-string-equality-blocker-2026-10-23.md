# B09-C01: string equality incorrectly captured by numeric folding

Status: **closed after approved bounded repair**; [closure](b09-c01-repair-2026-10-23.md).
The observations and commands below describe the original failure/stop.
B09 counter **1/3**. S1 complete; S2 unfinished and its admission withdrawn;
S3 not started. This is not a new AR or a change to R0's 9/9 denominator.

## Witness and standard

```xml
<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
  <xsl:output method="text"/>
  <xsl:template match="/"><xsl:value-of select="'0'='00'"/></xsl:template>
</xsl:stylesheet>
```

Expected `false`; observed `true` both in the S2 selected candidate and the
ordinary compiler. XPath 1.0 section 3.4 requires string equality when neither
operand is a node-set, Boolean or number; equal numeric conversions do not make
these two strings equal. [Normative comparison rules](https://www.w3.org/TR/1999/REC-xpath-19991116/#booleans).

The shared `parse_literal_comparison` reference correctly yields false.
However, `value_expression_compiler` calls `fold_xslt10_finite_comparison` before
that reference. Its `evaluate_xslt10` enables string-number conversion and
therefore folds the two quoted operands as equal zeroes. This pre-existing
shared-lowering defect is reproducible without the selected S2 candidate.
No shared semantic code was changed during B09.

Manual reproducer retained in `selected_value_breadth_tests.rs`:

```text
cargo test -p fastxslt --all-features b09_c01_string_equality_correctness_witness -- --ignored
```

It first asserts the correct shared literal-comparison result, then fails the
ordinary end-to-end expectation: actual `true`, expected `false`. It is explicitly
ignored as a **known failing manual witness**, not counted as a passing semantic
gate. Normal gate success after withdrawal does not resolve or conceal C01.

## Containment and accounting

S2 proposed only plain string equality/inequality through shared lowering.
Focused tests caught this before closure despite the unchanged corpus reporting
564 exact (+4 over S1), with ordinary still 2,504. Those candidate results are
preserved but **not retained progress**:
[selected candidate](b09-s2-selected-report-2026-10-23.txt),
[ordinary](b09-s2-baseline-report-2026-10-23.txt),
[candidate identity](b09-s2-run-identity-2026-10-23.json).

The complete S2 string-admission change was withdrawn, not narrowed to hide the
wrong answer for numeric-looking strings. A selected guard test pins that the
candidate family stays unsupported. Ordinary behavior was not relabeled or
silently changed. S1's integer-only comparisons remain separate.

S2 also exposed the existing splitter's limited handling of operators inside
quoted literals during inspection; those were excluded before implementation,
not the cause of C01. A Unicode source lint was fixed using an explicit combining
character escape. One overlapping log-capture attempt failed file sharing; a
fresh non-overlapping full candidate replay supplied the preserved reports.

## Requested disposition

Post-withdrawal [checkpoint](b09-review-2026-10-23.md): selected 560 and ordinary
2,504; standard gates/WASM pass while the explicit manual correctness witness
still fails. This is containment, not closure of the shared defect.

Approve a bounded shared-compiler repair: preserve string operand types for
equality/inequality, while retaining legitimate numeric conversion for arithmetic,
ordered comparisons and mixed number/string equality. Pin zero-padded/whitespace
numeric-looking strings, both equality operators, and unaffected numeric/mixed
controls. Then rerun focused controls, both full corpus profiles and all gates;
only afterward resume the declared S2 scope. No new ownership or public policy
appears necessary. Do not proceed to another breadth family around this defect.
