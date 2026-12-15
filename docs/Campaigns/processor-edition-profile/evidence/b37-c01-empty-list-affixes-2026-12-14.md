# B37 C01 — empty number lists and outer punctuation

2026-12-14 · Compatibility review before S2 · Scratch experiment only

## Accepted disposition

On 2026-12-14 the maintainer accepted the following recommendation and
the archival losses in both profiles under ADR-0025. The investigation
below records the pre-change comparison. These are intentional
standards-driven differences from archived outputs. No expected output,
doubt metadata, exclusion, comparator or denominator changes.

## Recommendation reviewed

Supersede the September rule that suppresses outer punctuation for empty
single and multiple lists in XSLT 1.0 compatibility mode. Use the same empty
sequence formatter as the any-level path. Keep modern execution, explicit
value recovery, admission and all comparison rules fixed. This affects
already observable output under the ordinary compiler. [ADR-0025](../../../ADR/ADR-0025-compilation-graph-scoped-processor-edition-policy.md#resolving-ambiguity-in-the-selected-edition)
requires review for changes to an established compatibility contract.

Lotus numbering31 starts with a title outside the counted lineage. Its
archived result omits punctuation. The selected compiler still refuses its
format. The [shared executor](../../../../crates/fastxslt/src/runtime/number_executor.rs)
returns no string for a missing patterned single or empty multiple lineage.
The [any-level path](../../oasis-xslt10/evidence/numbers/oasis-xslt10-empty-any-number-list-2026-09-07.md)
already formats the empty list.

## Interpretation

[XSLT 1.0 §7.7](https://www.w3.org/TR/1999/REC-xslt-19991116/#number)
constructs a list and converts it to a string. [§7.7.1](https://www.w3.org/TR/1999/REC-xslt-19991116/#convert)
places outer punctuation at the edges of that string. Interior separators
only occur between numbers. [Errata E23 and E24](https://www.w3.org/1999/11/REC-xslt-19991116-errata/)
address any-level list construction and explicit value recovery respectively.
Neither directs the formatter to discard affixes for an empty lineage.

[XSLT 2.0 §12.3](https://www.w3.org/TR/xslt20/#convert) explicitly requires
each outer token once, as does [XSLT 3.0 §12.4](https://www.w3.org/TR/xslt-30/#convert).
The same list-to-string operation exists in 1.0. The 2.0 compatibility
notes in Appendix J.1 identify no intentional change to this case. This
reading needs no newer expression semantics.

The [September single-level trial](../../oasis-xslt10/evidence/numbers/oasis-xslt10-number-value-lexical-recovery-2026-09-23.md)
rejected affix emission after two Lotus losses. The
[format fallback record](../../oasis-xslt10/evidence/numbers/oasis-xslt10-number-format-fallback-2026-09-27.md)
also retained suppression. Adoption would invalidate the punctuation rationale
for excluding [Microsoft 84683](../../oasis-xslt10/evidence/accounting-and-oracles/oasis-xslt10-empty-number-list-reference-2026-09-26.md).
Its catalog doubt about the period and newline remains. [Microsoft 91027](../../oasis-xslt10/evidence/accounting-and-oracles/oasis-xslt10-number-format-reference-inconsistency-2026-09-28.md)
also has a separate disagreement about reusing punctuation as a separator.
Review these independently before changing any classification. Neither
received new credit in this experiment.

## OASIS XSLT/XPath CD04 replay

Both controls reproduced the B37 S1 reports line for line. Verified all
591 source and two report hashes in the [S1 identity](b37-s01-run-identity-2026-12-14.json).
Each run retained all 3,173 terminal dispositions.

| Profile | Exact control → trial | Mismatches | Expected-error credits | Execution failures | Comparator unsupported | Unusable references |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Selected legacy / strict 1.0 | 1,695 → 1,693 | 16 → 18 | 138 | 15 | 1 | 18 |
| Ordinary / modern preprocessing | 2,493 → 2,472 | 27 → 48 | 423 | 49 | 4 | 70 |

Every changed case went from exact to mismatch. Selected changed Lotus
numbering22 and 71. Ordinary changed those two plus 03, 08, 10, 31, 33–44,
46, 66 and 90. The sets overlap. Of these, 66 and 71 carry doubt metadata.
No other report changes beyond the corresponding counters and mismatch lists.
Ordinary compilation still applies XSLT 1.0 compatibility to these instructions.
The selected refusal for numbering31 stayed in place.

## Reproduction

Use the S1 source state and run `./scripts/measure-oasis-xslt10.ps1 -TraceCase '#'`
with defaults, then with `-ProcessorProfile selected-legacy -PreprocessingProfile strict-xslt10`.
Repeat in an isolated copy with this insertion immediately before the final
`Ok(formatted)` in `number_executor::evaluate` only.

```rust
if *xslt10_compatibility && value.is_none() && formatted.is_none()
    && matches!(level, NumberLevel::Single | NumberLevel::Multiple)
    && (!format.prefix.is_empty() || !format.suffix.is_empty())
{
    return Ok(Some(format_sequence_tokens(&[], format)));
}
```

Compare the report bodies and case-keyed comparison traces. Seven focused
numbering tests passed on the control and 14 pattern-filtered tests passed
in the isolated candidate. No workspace engine change or production gate
claim follows from this probe.

A second isolated ordinary replay printed the full escaped actual string
instead of truncating the diagnostic trace at 16,384 characters. Both
reports reproduced their respective first runs. Checked all 2,524 paired
comparison traces. The 21 changed outputs differ solely by inserted
punctuation and spaces, including the long outputs of 03 and 10. Both
selected differences were five insertions of `() ` each.

### Independent witness

Use `<doc><chapter/></doc>`, a 1.0 stylesheet applying templates to
`doc/chapter` and a chapter template with six `xsl:number` instructions
counting `section`, separated by literal vertical bars. Repeat with each
level set uniformly to single, multiple and any. For formats `(1)`,
`i.`, `[1-1]`, `1-1`, `1` and `*`, the three isolated Rust tests
all produced `()|.|[]|||**` before a sentinel. An independent in-memory
.NET 10.0.16 XslCompiledTransform probe using for-each over the same
chapter produced the same six fields at each level. This tests outer
tokens, absence of inner separators and absence of an invented number.

## Integrated verification

All three levels now report missing positional numbers to one formatting
path. The shared formatter emits only outer tokens in this case. The
modern and legacy compilers agree on the dynamic format witness. Explicit
value recovery exits independently. The first-party separator test now
expects both copies of the sole equals sign for an empty multiple list.

Both [selected](b37-c01-selected-report-2026-12-14.txt) and
[ordinary](b37-c01-baseline-report-2026-12-14.txt) reports reproduced the
trial line for line. Verified all [591 sources and two reports](b37-c01-run-identity-2026-12-14.json).
The direct matrix, dynamic whitespace, cancellation, exact and one-less
node visit and result limits, reuse and E24 controls passed. Passed 17
release numbering tests, 647 selected tests, 3,011 runnable workspace
tests, repository checks and the official WASM build.
