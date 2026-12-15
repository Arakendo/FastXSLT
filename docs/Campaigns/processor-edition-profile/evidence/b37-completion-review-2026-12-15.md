# B37 completion review, 2026-12-15

**Continue under standing maintainer authorization.** All 30 slices and seven repairs closed. No unresolved regression, provisional blocker or unproductive streak remains. The [register](../breadth-workflow.md#live-b37-register-2026-12-14) records individual witnesses, boundaries and checks. The selected profile remains incomplete and crate-private. There is no change to promotion, defaults or public selection.

## OASIS XSLT/XPath CD04

Both profiles replayed the same 3,173 cases from the [B36 close](b36-s30-run-identity-2026-12-14.json) through the [B37 close](b37-s30-run-identity-2026-12-15.json). All 74 report hashes and catalog denominators were rechecked across 37 B37 checkpoints.

| Measure | Selected legacy processor with strict preprocessing | Ordinary baseline |
| --- | ---: | ---: |
| Exact XML comparisons | 1,694 → 1,843 (+149) | 2,493 → 2,472 (−21) |
| Expected-error credits | 138 → 141 | 423 unchanged |
| XML mismatches | 16 → 18 | 27 → 48 |
| Execution failures | 15 unchanged | 49 unchanged |

The [approved empty-list correction](b37-c01-empty-list-affixes-2026-12-14.md) accounts for the two selected and 21 ordinary archival losses. All ordinary reports after C01 are byte-identical to C01. Selected FXAR0031 unsupported initializations fell from 1,222 to 1,061. Selected successes rose from 1,767 to 1,926. The change includes 149 net exact gains, two additional mismatches, two layout exclusions and six unusable-reference exclusions. Within the exact total, normalized non-XML passes rose from 14 to 15. Both profiles still lack two principal sources and one supplemental stylesheet. No exclusions or expected errors contribute to the exact count.

## Selected movement

The table links each closing identity. S7 includes C02 once. The [intermediate S7 run](b37-s07-run-identity-2026-12-14.json) reached 1,736 before the graph linker repair recovered six cases, including two temporary mismatches.

| Checkpoint | Family | Exact change | Exact total |
| --- | --- | ---: | ---: |
| [S1](b37-s01-run-identity-2026-12-14.json) | Alphabetic multi-level numbering | +1 | 1,695 |
| [C01](b37-c01-run-identity-2026-12-14.json) | Empty numbering lists | −2 | 1,693 |
| [S2](b37-s02-run-identity-2026-12-14.json) | Key indexing with text() | +1 | 1,694 |
| [S3](b37-s03-run-identity-2026-12-14.json) | Key lookup followed by an attribute | +1 | 1,695 |
| [S4](b37-s04-run-identity-2026-12-14.json) | Static prefixed elements with explicit namespace | +25 | 1,720 |
| [S5](b37-s05-run-identity-2026-12-14.json) | Static prefixed elements with inherited bindings | +7 | 1,727 |
| [S6](b37-s06-run-identity-2026-12-14.json) | Qualified key names | +2 | 1,729 |
| [S7](b37-c02-run-identity-2026-12-14.json) | Literal elements using attribute sets | +13 | 1,742 |
| [S8](b37-s08-run-identity-2026-12-14.json) | Fractional numbering values | +1 | 1,743 |
| [S9](b37-s09-run-identity-2026-12-14.json) | Attribute sets referring to other sets | +6 | 1,749 |
| [S10](b37-s10-run-identity-2026-12-14.json) | Scalar key use and numeric lookups | +2 | 1,751 |
| [S11](b37-s11-run-identity-2026-12-14.json) | Localized sorting | +7 | 1,758 |
| [S12](b37-s12-run-identity-2026-12-14.json) | Leading attribute groups | +30 | 1,788 |
| [S13](b37-s13-run-identity-2026-12-15.json) | Default decimal format special strings | +5 | 1,793 |
| [S14](b37-s14-run-identity-2026-12-15.json) | Shallow copies with a static attribute | +5 | 1,798 |
| [S15](b37-s15-run-identity-2026-12-15.json) | Namespace aliases | +9 | 1,807 |
| [S16](b37-s16-run-identity-2026-12-15.json) | Custom minus signs | +3 | 1,810 |
| [S17](b37-s17-run-identity-2026-12-15.json) | Local namespace exclusion | +5 | 1,815 |
| [S18](b37-s18-run-identity-2026-12-15.json) | Custom scaling markers | +2 | 1,817 |
| [S19](b37-s19-run-identity-2026-12-15.json) | Attribute sets on shallow copies | +8 | 1,825 |
| [S20](b37-s20-run-identity-2026-12-15.json) | Negative subpicture prefixes | +1 | 1,826 |
| [S21](b37-s21-run-identity-2026-12-15.json) | HTML public identifiers | +4 | 1,830 |
| [S22](b37-s22-run-identity-2026-12-15.json) | HTML system identifiers | +2 | 1,832 |
| [S23](b37-s23-run-identity-2026-12-15.json) | Local variable aliases | +1 | 1,833 |
| [S24](b37-s24-run-identity-2026-12-15.json) | Custom optional digits and pattern separators | +3 | 1,836 |
| [S25](b37-s25-run-identity-2026-12-15.json) | Custom decimal and grouping separators | +2 | 1,838 |
| [S26](b37-s26-run-identity-2026-12-15.json) | Implicit multiple numbering from a named boundary | +1 | 1,839 |
| [S27](b37-s27-run-identity-2026-12-15.json) | Relative descendant copies | +1 | 1,840 |
| [S28](b37-s28-run-identity-2026-12-15.json) | Numeric sorting with language and case hints | +1 | 1,841 |
| [S29](b37-s29-run-identity-2026-12-15.json) | Multiple numbering from the document boundary | +1 | 1,842 |
| [S30](b37-s30-run-identity-2026-12-15.json) | Explicit single-level position values | +1 | 1,843 |

## Repairs and verification

- C01 restored prefix and suffix output around empty numbering lists.
- C02 deferred attribute-set linking until the graph was available.
- C03 and C04 charged static and context-derived result attribute strings before retention.
- C05 resolved namespace alias prefixes in the declaration context.
- C06 delayed parentless global payload copies until node admission.
- C07 enforced the declared ASCII limit for local alias sources.

The final run passed 679 focused and 3,055 runnable workspace tests (105 ignored), all repository checks and the official WASM build. The S27 empty-element test expectation and S28 historical combination guards were corrected. S30 extracted number-value eligibility after Clippy flagged the function length. All affected gates were rerun successfully.

## Next action

Start [B38](../breadth-workflow.md#live-b38-register-2026-12-15) with Lotus copy49. The selected replay refuses @* at bytes 500..527 inside an otherwise empty literal element. Check the shared attribute attachment path for xml:lang, qualified names, retention limits and cancellation before admission. Keep named attribute selectors, unions, shallow-copy parents, preceding content, and general recovery changes outside the slice. In the non-error trace with unique stylesheet filenames, 166 variable, 72 output and 29 copy-of starts remain. Two copy-of starts use @*, with only copy49 in the targeted context. This exercises a smaller existing surface than document acquisition or general variable constructors.
