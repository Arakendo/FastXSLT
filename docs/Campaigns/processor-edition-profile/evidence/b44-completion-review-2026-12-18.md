# B44 completion review, 2026-12-18

**Continue under standing maintainer authorization.** All 30 slices and seven separate repairs passed. No unresolved regression, provisional blocker or unproductive streak remains. The [register](../breadth-workflow.md#live-b44-register-2026-12-18) records scope, exclusions and tests. The selected profile remains incomplete and crate-private. No public contract, default, corpus rule or promotion changed.

## OASIS XSLT/XPath CD04

All 37 paired runs conserved 3,173 catalog cases per profile. All 74 report hashes matched their recorded identities. Every ordinary report was byte-identical to the [opening baseline](b43-s30-baseline-report-2026-12-18.txt). Compare the [opening](b43-s30-run-identity-2026-12-18.json) and [closing](b44-s30-run-identity-2026-12-18.json) identities.

| Measure | [Selected XSLT 1.0, strict preprocessing](b44-s30-selected-report-2026-12-18.txt) | [Ordinary, modern preprocessing](b44-s30-baseline-report-2026-12-18.txt) |
| --- | ---: | ---: |
| Exact XML comparisons | 2,019 to 2,038 (+19) | 2,472 unchanged |
| Expected-error credits | 146 unchanged | 423 unchanged |
| XML mismatches | 19 to 21 | 48 unchanged |
| Execution failures | 15 unchanged | 49 unchanged |
| Unusable references | 33 to 34 | 70 unchanged |
| Unsupported comparisons | 1 unchanged | 4 unchanged |

Selected FXAR0031 refusals fell from 870 to 847. Successful executions rose from 2,112 to 2,135. Four additional executions earned no exact credit. Lotus namespace32 and namespace34 now mismatch as in ordinary because the template namespace http://test differs from the source namespace test. Microsoft Number__91022 has an unusable reference and Number__91028 falls under the existing discretionary policy. Two missing principal sources and one missing supplemental stylesheet remain excluded. Original expectations were preserved.

## Selected movement

| Run identity | Witness and change | Exact change | Exact total |
| --- | --- | ---: | ---: |
| [S01](b44-s01-run-identity-2026-12-18.json) | Lotus namespace32 and namespace34, scalar access to filtered namespaces. Both now mismatch as in ordinary. | +0 | 2,019 |
| [S02](b44-s02-run-identity-2026-12-18.json) | Microsoft bvt078 exact, bvt061 and 91028 advanced on qualified match unions. | +1 | 2,020 |
| [S03](b44-s03-run-identity-2026-12-18.json) | Microsoft bvt061 and 91022, decimal numbering literals. | +0 | 2,020 |
| [S04](b44-s04-run-identity-2026-12-18.json) | Microsoft bvt061 and 91022, quoted numeric literals. | +0 | 2,020 |
| [S05](b44-s05-run-identity-2026-12-18.json) | Microsoft 91028, mode dispatch across qualified descendant names. | +0 | 2,020 |
| [S06](b44-s06-run-identity-2026-12-18.json) | Microsoft bvt061 and 91022, leading-dot decimal literals. | +0 | 2,020 |
| [S07](b44-s07-run-identity-2026-12-18.json) | Microsoft 91031 exact, 91022 unusable reference and bvt061 advanced on negative integer numbering. | +1 | 2,021 |
| [S08](b44-s08-run-identity-2026-12-18.json) | Lotus match15 and Microsoft MatchPatternVariation7, indexed middle child and last leaf. | +2 | 2,023 |
| [S09](b44-s09-run-identity-2026-12-18.json) | Microsoft 91028, qualified single-level count union. | +0 | 2,023 |
| [S10](b44-s10-run-identity-2026-12-18.json) | Microsoft 91028, multiple-level count with document arm. | +0 | 2,023 |
| [S11](b44-s11-run-identity-2026-12-18.json) | Microsoft 91028, any-level numbering. Discretionary policy exclusion. | +0 | 2,023 |
| [S12](b44-s12-run-identity-2026-12-18.json) | Lotus namespace04, qualified attribute presence. | +1 | 2,024 |
| [S13](b44-s13-run-identity-2026-12-18.json) | Lotus select71, overlapping child unions. | +0 | 2,024 |
| [S14](b44-s14-run-identity-2026-12-18.json) | Lotus axes113, rooted descendant match by attribute equality. | +0 | 2,024 |
| [S15](b44-s15-run-identity-2026-12-18.json) | Lotus lre01 and output85, static qualified literal attributes. | +2 | 2,026 |
| [S16](b44-s16-run-identity-2026-12-18.json) | Microsoft 77575, wildcard child in a literal attribute. | +1 | 2,027 |
| [S17](b44-s17-run-identity-2026-12-18.json) | Lotus select71, positioned reverse-sibling union. Mixed-document expression still refused. | +0 | 2,027 |
| [S18](b44-s18-run-identity-2026-12-18.json) | Microsoft 77531, named child in a literal attribute. | +1 | 2,028 |
| [S19](b44-s19-run-identity-2026-12-18.json) | Microsoft 77870, implicit context name. | +1 | 2,029 |
| [S20](b44-s20-run-identity-2026-12-18.json) | Microsoft 77582, two attributes and first child text. | +1 | 2,030 |
| [S21](b44-s21-run-identity-2026-12-18.json) | Lotus axes131, nested iteration position. Computed count attributes still refused. | +0 | 2,030 |
| [S22](b44-s22-run-identity-2026-12-18.json) | Microsoft 77579 and 77580, escaped braces around a parenthesized attribute. | +2 | 2,032 |
| [S23](b44-s23-run-identity-2026-12-18.json) | Microsoft 77571, attribute and child element/text union. | +1 | 2,033 |
| [S24](b44-s24-run-identity-2026-12-18.json) | Lotus idkey59, child-name union for key use. | +0 | 2,033 |
| [S25](b44-s25-run-identity-2026-12-18.json) | Lotus idkey59, integer key iteration. | +1 | 2,034 |
| [S26](b44-s26-run-identity-2026-12-18.json) | Microsoft MatchPatternVariation2, positional match pair. C07 verified the final guard. | +1 | 2,035 |
| [S27](b44-s27-run-identity-2026-12-18.json) | Lotus attribvaltemplate05, literal prefix and descendant attribute. | +1 | 2,036 |
| [S28](b44-s28-run-identity-2026-12-18.json) | Microsoft 77577, literal escaped prefix and first direct text. | +1 | 2,037 |
| [S29](b44-s29-run-identity-2026-12-18.json) | Microsoft 91690, simple descendant key use. Refusal moved to substring. | +0 | 2,037 |
| [S30](b44-s30-run-identity-2026-12-18.json) | Microsoft 91690, context substring with two unsigned literal bounds. | +1 | 2,038 |

## Repairs and verification

The following repairs are outside the slice count. Each retained both report totals.

- [C01](b44-c01-run-identity-2026-12-18.json) corrected original UTF-16 attribute spans in 19 diagnostic traces.
- [C02](b44-c02-run-identity-2026-12-18.json) charged XML reference expansion before final allocation, with cancellation in counting and emission.
- [C03](b44-c03-run-identity-2026-12-18.json) restored controlled source traversal and retention in attribute value templates.
- [C04](b44-c04-run-identity-2026-12-18.json) charged computed iteration fragments and compared borrowed fragments without retaining a second string.
- [C05](b44-c05-run-identity-2026-12-18.json) borrowed the preceding sibling range. At 65,536 siblings the rejected traversal peak fell from 524,288 to 8 requested bytes, excluding fixture and path preparation.
- [C06](b44-c06-run-identity-2026-12-18.json) charged lexical name components, separators and decimal counts before retention.
- [C07](b44-c07-run-identity-2026-12-18.json) restored ASCII admission limits in positional matches and three attribute forms. Unicode data and ordinary name support remain intact.

All 37 runs passed focused checks, repository verification and the official wasm32-unknown-unknown build. Earlier Clippy findings, stale S15 exclusion, S16 fixture issue and S26 over-admission were resolved and retested. S30 passed 932 focused tests and 3,332 workspace tests with 105 ignored. The register retains individual controls and outcomes.

## Next action

Open B45 at 0/30. Prioritize Lotus output_output19 at 104..151 over extending key grammar. It isolates an explicit XML US-ASCII request with an existing shared byte encoder and a selected refusal. Check byte parity and limits first. Keep implicit output, other methods, CDATA expansion, module merging and new encodings outside this objective.
