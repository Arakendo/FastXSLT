# B34 completion review, 2026-12-13

**Continue under standing maintainer authorization.** All 30 slices and four separate repairs closed. No unexplained regression, provisional blocker or unproductive streak remains. The crate-private profile, default behavior and promotion status are unchanged.

## Corpus results

Each replay conserved all 3,173 OASIS XSLT/XPath CD04 cases. Selected legacy with strict XSLT 1.0 preprocessing gained **45 exact matches**, from [1,530](b33-s30-selected-report-2026-12-12.txt) to [1,575](b34-s30-selected-report-2026-12-13.txt). Initialization rose from 1,602 to 1,649 and successful executions from 1,587 to 1,634. Of the 1,521 remaining initialization failures, 1,358 were unsupported FXAR0031, down from 1,407. Six XML mismatches and 15 execution failures remained.

S17 accounts for the difference between 49 fewer FXAR0031 refusals and 45 additional exact matches. Two successful sorts reached existing host-collation exclusions (3 to 5). Two misplaced sorts raised expected-error credits from 136 to 138, leaving 287 nonsemantic failures uncredited and three infrastructure exclusions among 431 expected-error cases. No comparator changes or additional credits.

Ordinary baseline with modern preprocessing remained **2,497 exact**. All 34 ordinary reports were byte-identical from [B33 close](b33-s30-baseline-report-2026-12-12.txt) through [B34 close](b34-s30-baseline-report-2026-12-13.txt). See the [opening identity](b33-s30-run-identity-2026-12-12.json), [closing identity](b34-s30-run-identity-2026-12-13.json) and [slice register](../breadth-workflow.md#live-b34-register-2026-12-12). These are separate archival measurements with no conformance claim.

## Slice results

| Slice | Bounded family | Selected exact before → after (Δ) | Witnesses and disposition changes | Replays |
| --- | --- | ---: | --- | --- |
| S1 | Single-level numbering with two to five count names | 1,530 → 1,532 (+2) | Lotus numbering28 and 47. | [Selected](b34-s01-selected-report-2026-12-12.txt), [ordinary](b34-s01-baseline-report-2026-12-12.txt) |
| S2 | Named from boundary with explicit count | 1,532 → 1,534 (+2) | Lotus numbering62 and 63. Lotus axes59 reached namespace iteration without credit. | [Selected](b34-s02-selected-report-2026-12-12.txt), [ordinary](b34-s02-baseline-report-2026-12-12.txt) |
| S3 | Single-level numbering with two to five from names | 1,534 → 1,537 (+3) | Lotus numbering72–74. | [Selected](b34-s03-selected-report-2026-12-12.txt), [ordinary](b34-s03-baseline-report-2026-12-12.txt) |
| S4 | Qualified child text sort key in dispatch | 1,537 → 1,538 (+1) | Microsoft Sorting 77539. | [Selected](b34-s04-selected-report-2026-12-12.txt), [ordinary](b34-s04-baseline-report-2026-12-12.txt) |
| S5 | Static case order on a numeric context sort in iteration | 1,538 → 1,540 (+2) | Microsoft Sorting 91704 and Sorting_Sort_SortOnNumbersWithAttributeCaseOrder. | [Selected](b34-s05-selected-report-2026-12-12.txt), [ordinary](b34-s05-baseline-report-2026-12-12.txt) |
| S6 | Qualified numeric attribute sort key in dispatch | 1,540 → 1,541 (+1) | Microsoft Sorting_SortOnAttributeWithNamespacePrefix. | [Selected](b34-s06-selected-report-2026-12-12.txt), [ordinary](b34-s06-baseline-report-2026-12-12.txt) |
| S7 | Union of two child paths as a dispatch text sort key | 1,541 → 1,542 (+1) | Lotus sort26. | [Selected](b34-s07-selected-report-2026-12-12.txt), [ordinary](b34-s07-baseline-report-2026-12-12.txt) |
| S8 | `boolean($v)` in value-of | 1,542 → 1,543 (+1) | Lotus boolean43. A childless global converted to false. | [Selected](b34-s08-selected-report-2026-12-12.txt), [ordinary](b34-s08-baseline-report-2026-12-12.txt) |
| S9 | Subtraction of two bound variables | 1,543 → 1,544 (+1) | Lotus math08. | [Selected](b34-s09-selected-report-2026-12-12.txt), [ordinary](b34-s09-baseline-report-2026-12-12.txt) |
| S10 | Explicit position equality with a variable in either order | 1,544 → 1,546 (+2) | Lotus position18 and variable08. | [Selected](b34-s10-selected-report-2026-12-12.txt), [ordinary](b34-s10-baseline-report-2026-12-12.txt) |
| S11 | Grouped path with a variable predicate and child step | 1,546 → 1,548 (+2) | Microsoft Variables 78116 and 78354. | [Selected](b34-s11-selected-report-2026-12-12.txt), [ordinary](b34-s11-baseline-report-2026-12-12.txt) |
| S12 | Two-step iteration with literal attribute equality | 1,548 → 1,549 (+1) | Microsoft Sorting 77526. Sorting 77569 reached the nested numeric sort. | [Selected](b34-s12-selected-report-2026-12-12.txt), [ordinary](b34-s12-baseline-report-2026-12-12.txt) |
| S13 | Numeric context sort in dispatch | 1,549 → 1,550 (+1) | Microsoft Sorting 77569. | [Selected](b34-s13-selected-report-2026-12-12.txt), [ordinary](b34-s13-baseline-report-2026-12-12.txt) |
| S14 | Absolute path ending in `ancestor-or-self::*` | 1,550 → 1,551 (+1) | Lotus axes119. | [Selected](b34-s14-selected-report-2026-12-12.txt), [ordinary](b34-s14-baseline-report-2026-12-12.txt) |
| S15 | Child then wildcard attribute dispatch | 1,551 → 1,552 (+1) | Lotus copy61 used existing late attribute recovery. | [Selected](b34-s15-selected-report-2026-12-12.txt), [ordinary](b34-s15-baseline-report-2026-12-12.txt) |
| S16 | Three to eight additive terms with optional products | 1,552 → 1,555 (+3) | Lotus math97–99. | [Selected](b34-s16-selected-report-2026-12-12.txt), [ordinary](b34-s16-baseline-report-2026-12-12.txt) |
| S17 | Two-path unions in iteration and its sort key | 1,555 → 1,555 (0) | Microsoft Sorting 78286 and 78291 executed under existing host-collation exclusions. Misplaced sorts in 78288 and 84006 earned two separate XTSE0010 credits. | [Selected](b34-s17-selected-report-2026-12-12.txt), [ordinary](b34-s17-baseline-report-2026-12-12.txt) |
| S18 | `/ROOT/node()` in iteration and dispatch | 1,555 → 1,557 (+2) | Microsoft Sorting 89762 and 89763. | [Selected](b34-s18-selected-report-2026-12-12.txt), [ordinary](b34-s18-baseline-report-2026-12-12.txt) |
| S19 | Parent or ancestor node dispatch | 1,557 → 1,559 (+2) | Lotus node20 and 21. | [Selected](b34-s19-selected-report-2026-12-12.txt), [ordinary](b34-s19-baseline-report-2026-12-12.txt) |
| S20 | Rooted dispatch with nested attribute equality | 1,559 → 1,559 (0) | Lotus select81 reached `..//text()` without credit. | [Selected](b34-s20-selected-report-2026-12-13.txt), [ordinary](b34-s20-baseline-report-2026-12-13.txt) |
| S21 | Parent-relative and rooted descendant text dispatch | 1,559 → 1,560 (+1) | Lotus select81. | [Selected](b34-s21-selected-report-2026-12-13.txt), [ordinary](b34-s21-baseline-report-2026-12-13.txt) |
| S22 | Indexed processing-instruction dispatch | 1,560 → 1,561 (+1) | Lotus position71. | [Selected](b34-s22-selected-report-2026-12-13.txt), [ordinary](b34-s22-baseline-report-2026-12-13.txt) |
| S23 | Rooted descendant then named child dispatch | 1,561 → 1,562 (+1) | Microsoft Attributes 89435 reached source subset parsing under unchanged DTD rules. | [Selected](b34-s23-selected-report-2026-12-13.txt), [ordinary](b34-s23-baseline-report-2026-12-13.txt) |
| S24 | `namespace::*` iteration with simple focus reads | 1,562 → 1,562 (0) | Lotus namespace33 and axes59 retained their first refusals. Tests verified shared namespace body checks and focus restoration. | [Selected](b34-s24-selected-report-2026-12-13.txt), [ordinary](b34-s24-baseline-report-2026-12-13.txt) |
| S25 | Explicit context in `namespace-uri(.)` | 1,562 → 1,563 (+1) | Lotus namespace33. | [Selected](b34-s25-selected-report-2026-12-13.txt), [ordinary](b34-s25-baseline-report-2026-12-13.txt) |
| S26 | Indexed child paths between attribute and preceding or following axes | 1,563 → 1,569 (+6) | Lotus axes103–107 and 111. S27 verified per-parent indexing on the preceding axis. | [Selected](b34-s26-selected-report-2026-12-13.txt), [ordinary](b34-s26-baseline-report-2026-12-13.txt) |
| S27 | Two dispatch arms filtered by child or attribute equality | 1,569 → 1,571 (+2) | Lotus select45 and 51. | [Selected](b34-s27-selected-report-2026-12-13.txt), [ordinary](b34-s27-baseline-report-2026-12-13.txt) |
| S28 | `translate()` with one literal and two concatenated variables | 1,571 → 1,573 (+2) | Lotus string138 and 139. | [Selected](b34-s28-selected-report-2026-12-13.txt), [ordinary](b34-s28-baseline-report-2026-12-13.txt) |
| S29 | Nonempty child condition in xsl:if | 1,573 → 1,574 (+1) | Lotus predicate37. | [Selected](b34-s29-selected-report-2026-12-13.txt), [ordinary](b34-s29-baseline-report-2026-12-13.txt) |
| S30 | First and last position conjunctions in filtered dispatch unions | 1,574 → 1,575 (+1) | Lotus select48. | [Selected](b34-s30-selected-report-2026-12-13.txt), [ordinary](b34-s30-baseline-report-2026-12-13.txt) |

## Repairs and verification

Four shared repairs preserved both reports. [C01](b34-c01-run-identity-2026-12-12.json) borrowed attribute IDs during lookup. [C02](b34-c02-run-identity-2026-12-12.json) restricted numeric sort trimming to XML whitespace. [C03](b34-c03-run-identity-2026-12-12.json) enforced legacy numeric conversion in arithmetic. [C04](b34-c04-run-identity-2026-12-12.json) preserved Boolean and node-set equality in positional comparisons.

Focused, repository and official WASM gates passed. Closing verification ran 586 focused and 2,936 runnable workspace tests with 105 ignored. S29's initial Markdown check failed on draft-relative links and passed on a full rerun after moving the draft to its destination. The review verified both stored report hashes and both raw terminal totals for each of the 34 pairs. No unresolved gate failures.

## Next action

Open [B35](../breadth-workflow.md#live-b35-register-2026-12-13) with a review of id() dispatch in idkey56 and copy16. These have existing iteration counterparts. The recurring Microsoft named-template pair additionally needs safe variable coercion and recursive argument arithmetic, and the other repeated condition depends on current() across two axes. Keep those separate.
