# B40 completion review, 2026-12-17

**Continue under standing maintainer authorization.** All 30 slices and four shared repairs closed. No unresolved regression, provisional blocker or unproductive streak remains. The [register](../breadth-workflow.md#live-b40-register-2026-12-16) records each scope and its exclusions. The selected processor remains incomplete and crate-private. Production defaults, public contracts and promotion status are unchanged.

## OASIS XSLT/XPath CD04

From the [B39 close](b39-s30-run-identity-2026-12-16.json) through the [B40 close](b40-s30-run-identity-2026-12-17.json), all 34 ordinary reports were byte-identical to the opening report. Rechecked all 68 report hashes and the catalog and terminal totals of 3,173 per replay.

| Measure | [Selected XSLT 1.0, strict preprocessing](b40-s30-selected-report-2026-12-17.txt) | [Ordinary, modern preprocessing](b40-s30-baseline-report-2026-12-17.txt) |
| --- | ---: | ---: |
| Exact comparisons | 1,915 to 1,935 (+20) | 2,472 unchanged |
| Expected-error credits | 142 to 144 | 423 unchanged |
| XML mismatches | 19 unchanged | 48 unchanged |
| Execution failures | 15 unchanged | 49 unchanged |
| Unusable reference results | 26 unchanged | 70 unchanged |
| Unsupported comparisons | 1 unchanged | 4 unchanged |

Selected initializations rose from 2,016 to 2,036 and successful executions from 2,001 to 2,021. FXAR0031 refusals fell from 985 to 963. Microsoft 84634 and 84710 reached FXST0017 for local redeclarations of parameters, accounting for both new expected-error credits. Initialization error observations rose from 127 to 129 and uncredited nonsemantic errors fell from 283 to 281. The direct DTD inventory grew from 126 to 127 with the internal ID declaration in idkey58. Production DTD policy did not change.

Every zero-gain slice closed a specific admission blocker. The table records the next guard reached in each such case.

| Run identity | Scope and case movement | Selected exact gain |
| --- | --- | ---: |
| [S01](b40-s01-run-identity-2026-12-16.json) | Bare parent value, Microsoft 77809 | +1 |
| [S02](b40-s02-run-identity-2026-12-16.json) | Numeric template parameter default reached the recursive condition in Microsoft bvt008 and exposed two redeclarations | +0 |
| [S03](b40-s03-run-identity-2026-12-16.json) | Local variable comparison, Microsoft bvt008 | +1 |
| [S04](b40-s04-run-identity-2026-12-16.json) | Named descendants and attributes in one union, Microsoft 77874 | +1 |
| [S05](b40-s05-run-identity-2026-12-16.json) | Negated current-name union reached a count in Microsoft 84424 and child iteration in 84426 | +0 |
| [S06](b40-s06-run-identity-2026-12-16.json) | Rooted current-name count, Microsoft 84424 | +1 |
| [S07](b40-s07-run-identity-2026-12-16.json) | Iteration over children of same-name elements, Microsoft 84426 | +1 |
| [S08](b40-s08-run-identity-2026-12-16.json) | Earlier positions filtered by current name, Microsoft 84423 | +1 |
| [S09](b40-s09-run-identity-2026-12-16.json) | Key iteration with source variable, Microsoft Keys 10050 | +1 |
| [S10](b40-s10-run-identity-2026-12-16.json) | Prior position with variable name reached child iteration in Microsoft 84425 | +0 |
| [S11](b40-s11-run-identity-2026-12-16.json) | Variable-name child iteration reached the per-parent predicate in Microsoft 84425 | +0 |
| [S12](b40-s12-run-identity-2026-12-16.json) | Per-parent prior child comparison, Microsoft 84425 | +1 |
| [S13](b40-s13-run-identity-2026-12-16.json) | Quotient of grouped literals reached source quotients in Lotus math100 | +0 |
| [S14](b40-s14-run-identity-2026-12-16.json) | Three quotients with child operands reached variable operands in Lotus math100 | +0 |
| [S15](b40-s15-run-identity-2026-12-16.json) | Three quotients with variables, Lotus math100 | +1 |
| [S16](b40-s16-run-identity-2026-12-16.json) | Two-step key use reached filtered declarations in Lotus idkey16 and idkey36 | +0 |
| [S17](b40-s17-run-identity-2026-12-16.json) | Filtered key matches reached literal key reads in Lotus idkey16 and idkey36 | +0 |
| [S18](b40-s18-run-identity-2026-12-16.json) | Literal key lookup followed by two child steps, Lotus idkey16 and idkey36 | +2 |
| [S19](b40-s19-run-identity-2026-12-17.json) | Three literal remainders reached a rounded divisor in Lotus math101 | +0 |
| [S20](b40-s20-run-identity-2026-12-17.json) | Rounded source divisor reached grouped variable remainders in Lotus math101 | +0 |
| [S21](b40-s21-run-identity-2026-12-17.json) | Grouped remainders with variables, Lotus math101 | +1 |
| [S22](b40-s22-run-identity-2026-12-17.json) | Outermost ancestor-or-self and root identity, Lotus position106 | +1 |
| [S23](b40-s23-run-identity-2026-12-17.json) | Single CDATA target with implicit method, Lotus output29 and output30 | +2 |
| [S24](b40-s24-run-identity-2026-12-17.json) | Grouped descendant-or-self path with indexed child, Lotus position89 | +1 |
| [S25](b40-s25-run-identity-2026-12-17.json) | Grouped sibling union dispatch, Lotus axes91 | +1 |
| [S26](b40-s26-run-identity-2026-12-17.json) | ID iteration over a global string, Lotus idkey58 | +1 |
| [S27](b40-s27-run-identity-2026-12-17.json) | Grouped ancestor union filtered by last(), Lotus position80 reached the name constructor | +0 |
| [S28](b40-s28-run-identity-2026-12-17.json) | Grandparent dispatch after ancestor-depth filtering, Lotus axes84 | +1 |
| [S29](b40-s29-run-identity-2026-12-17.json) | Branching ancestor dispatch with outer-context value exclusion, Lotus axes86 | +1 |
| [S30](b40-s30-run-identity-2026-12-17.json) | Subtree attribute iteration reached named attribute union dispatch in Lotus copy25 | +0 |

## Shared repairs and verification

- [C01](b40-c01-run-identity-2026-12-16.json) restored document order for nested same-name child selections with a single preorder traversal.
- [C02](b40-c02-run-identity-2026-12-16.json) made all three prior-position predicates read a complete variable name before recognizing the separate `and` operator.
- [C03](b40-c03-run-identity-2026-12-17.json) corrected implicit HTML detection after non-XML whitespace and prevented CDATA wrapping in unqualified HTML elements.
- [C04](b40-c04-run-identity-2026-12-17.json) charged both string-value traversals for current-node and ancestor-set comparisons. Both profiles retained byte-identical results.

Each checkpoint passed focused tests, repository verification, the official WASM build and both conserved replays. The closing run passed 802 focused tests and 3,184 workspace tests with 105 ignored. Earlier failures were corrected and rerun, including the ambiguous S02 test substitution, stale comparison alias and S26 Clippy finding, S28 temporary draft links, C04 test predicate and S29 exclusion mutation. No expectation, comparison rule or resource ceiling changed.

## ADR-0004 review

The largest integration pressure remains in `matched_integration.rs`, where eligibility and instruction routing meet. S26 separated module binding collection. Keep selection predicates and arithmetic eligibility in their existing private modules, with `value_admission/mod.rs` routing to them. Review iteration eligibility as the next extraction candidate before broadening that routing. Retain the shared value compiler and serializer as owners of their existing semantics. C03 shared the XML whitespace test and kept the node writer and recursive reference aligned. The 2,084-line path_boolean_predicate.rs retained the existing context-comparison owner. C04 replaced unchecked calls in place and kept regression coverage in the separate string-control module. This review authorizes no new compiler or serializer path.

## Next action

Open [B41](../breadth-workflow.md#live-b41-register-2026-12-17) with Lotus copy25 at 753..792. The closing trace shows two matching document-self selections involving a variable and several single-case paths. Prefer the lower-risk childless apply-templates union of two named source attributes over document access or namespace iteration. Check shared union order and deduplication first. Exclude attribute construction, resource changes, modes and sorting. Keep the standalone implicit CDATA boundary pending broader edition-aware XHTML work.
