# B10-C01: numeric-string conversion accepts non-XML whitespace

Status: **closed after maintainer-authorized repair**; see [closure](b10-c01-repair-2026-10-23.md).
The original stop and reproduction below are preserved. R0's denominator is unchanged.

## Discovery and reproduction

After B10-S1, unchanged `Lotus/boolean_boolean14#1` (`1 = '001'`) and
`Lotus/boolean_boolean81#1` (`'001' = 1`) still refuse selected admission.
S2 declared bounded numeric/string equality, with conversion preflight before
admission. That preflight found:

```text
XPath: 1='\u{00A0}1\u{00A0}'    (the escapes denote actual NBSP characters)
Expected: false
Shared fold: Some(true)
Ordinary XSLT 1.0 compilation/execution: "true"
```

The stylesheet witness uses `&#xA0;` character references inside the XPath
string. The XML parser must preserve these characters; they are not XML `S`
whitespace. XPath 1.0 string-to-number conversion accepts the specified numeric
lexical form with surrounding XML whitespace, otherwise NaN. Numeric equality
with NaN is false. See [XPath 1.0 sections 3.4 and 4.4](https://www.w3.org/TR/1999/REC-xpath-19991116/#function-number)
and [XML whitespace production S](https://www.w3.org/TR/REC-xml/#NT-S).

Independent in-memory `System.Xml.Xsl.XslCompiledTransform` on .NET 10.0.13
returns **false** for the same stylesheet/source `<r/>`. No file/network
resolution is involved. This corroborates the standards reading; it does not
replace it or alter archival expected outputs.

Manual regression command:

```powershell
cargo test -p fastxslt --all-features b10_numeric_string_xml_whitespace_preflight -- --ignored
```

The test asserts the correct `(Some(false), "false")` pair and fails with
`(Some(true), "true")`. It is explicitly ignored in ordinary gates as a known
manual blocker witness, not passed, relaxed, or counted as conformance evidence.
Before the ignore marker was added it was executed as a normal focused test and
failed exactly this assertion. Retain it until a reviewed repair makes it a normal
passing regression.

## Owner and proposed repair boundary

`xpath/constant_boolean_experiment.rs::fold_xpath10_mixed_equality` converts
the string via `parse_xpath_number_literal`; that helper calls Rust `trim()`,
which removes Unicode whitespace including NBSP. Its reuse as a conversion
helper therefore accepts bytes outside XPath 1.0's numeric lexical space.
The witness reaches this shared owner through ordinary value compilation too.

Recommend authorizing a bounded shared conversion repair: separate or otherwise
correct XML-whitespace string-to-number conversion without changing unrelated
expression tokenization, Boolean string truth, string equality, modern semantics,
or selected admission. Pin XML S versus NBSP/other non-XML whitespace, malformed
numerals/NaN, operand symmetry, diagnostics and existing arithmetic behavior.
Audit direct callers affected by the repair; do not expand the grammar.

Repair should first replay both full profiles without admitting S2. Only after
repair closure may S2 resume its original declared scope. No new AR/ADR,
architectural owner, public contract or default is proposed. Maintainer
disposition is required by the campaign's correctness-stop rule.

## Retained progress

[S1](b10-s1-mixed-boolean-equality-2026-10-23.md) remains complete:
selected **569 → 575/3,173 (+6)**, ordinary **2,504/3,173 unchanged**.
S2 is incomplete and has no gain or admission; S3 has not started. The new
defect concerns numeric conversion, not S1's nonempty-string Boolean conversion.
Do not bypass it by narrowing S2's strings to the two archival witnesses.
