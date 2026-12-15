# B35 completion review, 2026-12-13

**Continue under standing maintainer authorization.** All 30 slices and eight separate repairs closed. No unresolved regression, provisional blocker or unproductive streak remains. The [campaign register](../breadth-workflow.md#live-b35-register-2026-12-13) retains the scopes and controls. No promotion, public API, default or authority change.

## Corpus results

Across the 3,173 OASIS XSLT/XPath CD04 cases the crate-private selected legacy processor with strict XSLT 1.0 preprocessing gained **47 exact XML matches**, from [1,575](b34-s30-selected-report-2026-12-13.txt) to [1,622](b35-s30-selected-report-2026-12-13.txt). Initializations rose from 1,649 to 1,696 and successful executions from 1,634 to 1,681. Of 1,474 initialization failures, 1,310 were FXAR0031 refusals, down from 1,358. S4 moved Lotus variable56 to an invalid duplicate-local diagnostic without credit. S6 exposed two parent attribute reads resolved by S7. The final ID steps brought three more cases to existing typed-ID parsing and advanced two other refusals to descendant patterns.

All 138 expected-error credits remained separate. Six XML mismatches and 15 execution failures remained. The closing report also records 14 normalized non-XML passes, two wrapped-text passes, one unsupported XML comparator, two missing principal sources and one missing supplemental stylesheet. Exclusions include 17 parser policy, five collation, 12 serialization layout and 15 unusable reference results. These categories are not additive conformance credits.

The ordinary declaration-driven processor with modern preprocessing stayed byte-identical to its [opening report](b34-s30-baseline-report-2026-12-13.txt) at [2,497 exact](b35-s30-baseline-report-2026-12-13.txt) throughout.

## Slice results

| Slice | Scope | Affected cases | Selected exact | Evidence |
|---|---|---|---:|---|
| S1 | Literal and two-step id() dispatch | Lotus copy16, idkey56 | 1,575 → 1,577 (+2) | [Selected](b35-s01-selected-report-2026-12-13.txt), [ordinary](b35-s01-baseline-report-2026-12-13.txt), [identity](b35-s01-run-identity-2026-12-13.json) |
| S2 | Qualified variable references | Lotus variable25, variable55 and Microsoft Variables 78162 | 1,577 → 1,580 (+3) | [Selected](b35-s02-selected-report-2026-12-13.txt), [ordinary](b35-s02-baseline-report-2026-12-13.txt), [identity](b35-s02-run-identity-2026-12-13.json) |
| S3 | Mixed wildcard/text iteration | Microsoft Miscellaneous 84002 | 1,580 → 1,581 (+1) | [Selected](b35-s03-selected-report-2026-12-13.txt), [ordinary](b35-s03-baseline-report-2026-12-13.txt), [identity](b35-s03-run-identity-2026-12-13.json) |
| S4 | Explicit context wildcard | Lotus variable56 reached duplicate local FXST0017 | 1,581 → 1,581 (+0) | [Selected](b35-s04-selected-report-2026-12-13.txt), [ordinary](b35-s04-baseline-report-2026-12-13.txt), [identity](b35-s04-run-identity-2026-12-13.json) |
| S5 | First namespace name reads | Lotus namespace28, position76 | 1,581 → 1,583 (+2) | [Selected](b35-s05-selected-report-2026-12-13.txt), [ordinary](b35-s05-baseline-report-2026-12-13.txt), [identity](b35-s05-run-identity-2026-12-13.json) |
| S6 | Two static sort keys | Microsoft Sorting 89749 and 89751 reached parent attribute reads | 1,583 → 1,583 (+0) | [Selected](b35-s06-selected-report-2026-12-13.txt), [ordinary](b35-s06-baseline-report-2026-12-13.txt), [identity](b35-s06-run-identity-2026-12-13.json) |
| S7 | Parent attribute reads | Microsoft Sorting 89749, 89751 | 1,583 → 1,585 (+2) | [Selected](b35-s07-selected-report-2026-12-13.txt), [ordinary](b35-s07-baseline-report-2026-12-13.txt), [identity](b35-s07-run-identity-2026-12-13.json) |
| S8 | First child of a named parent | Microsoft Keys 10051 | 1,585 → 1,586 (+1) | [Selected](b35-s08-selected-report-2026-12-13.txt), [ordinary](b35-s08-baseline-report-2026-12-13.txt), [identity](b35-s08-run-identity-2026-12-13.json) |
| S9 | Unicode child sort keys | Microsoft Sorting 77982 | 1,586 → 1,587 (+1) | [Selected](b35-s09-selected-report-2026-12-13.txt), [ordinary](b35-s09-baseline-report-2026-12-13.txt), [identity](b35-s09-run-identity-2026-12-13.json) |
| S10 | Named-mode root dispatch | Lotus select75 | 1,587 → 1,588 (+1) | [Selected](b35-s10-selected-report-2026-12-13.txt), [ordinary](b35-s10-baseline-report-2026-12-13.txt), [identity](b35-s10-run-identity-2026-12-13.json) |
| S11 | Grandchild count condition | Lotus axes85 | 1,588 → 1,589 (+1) | [Selected](b35-s11-selected-report-2026-12-13.txt), [ordinary](b35-s11-baseline-report-2026-12-13.txt), [identity](b35-s11-run-identity-2026-12-13.json) |
| S12 | Union of literal key results | Lotus select55 | 1,589 → 1,590 (+1) | [Selected](b35-s12-selected-report-2026-12-13.txt), [ordinary](b35-s12-baseline-report-2026-12-13.txt), [identity](b35-s12-run-identity-2026-12-13.json) |
| S13 | Child and key union | Lotus select54 | 1,590 → 1,591 (+1) | [Selected](b35-s13-selected-report-2026-12-13.txt), [ordinary](b35-s13-baseline-report-2026-12-13.txt), [identity](b35-s13-run-identity-2026-12-13.json) |
| S14 | Sorted key dispatch | Microsoft Keys SortNodesetReturnedByKey | 1,591 → 1,592 (+1) | [Selected](b35-s14-selected-report-2026-12-13.txt), [ordinary](b35-s14-baseline-report-2026-12-13.txt), [identity](b35-s14-run-identity-2026-12-13.json) |
| S15 | Named descendant of literal key | Lotus idkey34 | 1,592 → 1,593 (+1) | [Selected](b35-s15-selected-report-2026-12-13.txt), [ordinary](b35-s15-baseline-report-2026-12-13.txt), [identity](b35-s15-run-identity-2026-12-13.json) |
| S16 | Wildcard descendant key operand | Lotus idkey17 | 1,593 → 1,594 (+1) | [Selected](b35-s16-selected-report-2026-12-13.txt), [ordinary](b35-s16-baseline-report-2026-12-13.txt), [identity](b35-s16-run-identity-2026-12-13.json) |
| S17 | Nested key operand | Lotus idkey21 | 1,594 → 1,595 (+1) | [Selected](b35-s17-selected-report-2026-12-13.txt), [ordinary](b35-s17-baseline-report-2026-12-13.txt), [identity](b35-s17-run-identity-2026-12-13.json) |
| S18 | Outer current comparison | Microsoft XSLTFunctions 84421 | 1,595 → 1,596 (+1) | [Selected](b35-s18-selected-report-2026-12-13.txt), [ordinary](b35-s18-baseline-report-2026-12-13.txt), [identity](b35-s18-run-identity-2026-12-13.json) |
| S19 | Exact sibling position | Lotus position08, position93 | 1,596 → 1,598 (+2) | [Selected](b35-s19-selected-report-2026-12-13.txt), [ordinary](b35-s19-baseline-report-2026-12-13.txt), [identity](b35-s19-run-identity-2026-12-13.json) |
| S20 | Last sibling | Lotus match10 | 1,598 → 1,599 (+1) | [Selected](b35-s20-selected-report-2026-12-13.txt), [ordinary](b35-s20-baseline-report-2026-12-13.txt), [identity](b35-s20-run-identity-2026-12-13.json) |
| S21 | Position and attribute order | Lotus match17–19 | 1,599 → 1,602 (+3) | [Selected](b35-s21-selected-report-2026-12-13.txt), [ordinary](b35-s21-baseline-report-2026-12-13.txt), [identity](b35-s21-run-identity-2026-12-13.json) |
| S22 | Paired literal attributes | Lotus match08–09 | 1,602 → 1,604 (+2) | [Selected](b35-s22-selected-report-2026-12-13.txt), [ordinary](b35-s22-baseline-report-2026-12-13.txt), [identity](b35-s22-run-identity-2026-12-13.json) |
| S23 | Two same-name predicate arms | Microsoft Template_MatchPatternVariation5 and 6 | 1,604 → 1,606 (+2) | [Selected](b35-s23-selected-report-2026-12-13.txt), [ordinary](b35-s23-baseline-report-2026-12-13.txt), [identity](b35-s23-run-identity-2026-12-13.json) |
| S24 | Strict sibling upper bound | Microsoft Template_MatchPatternVariation4 | 1,606 → 1,607 (+1) | [Selected](b35-s24-selected-report-2026-12-13.txt), [ordinary](b35-s24-baseline-report-2026-12-13.txt), [identity](b35-s24-run-identity-2026-12-13.json) |
| S25 | Named element string comparisons | Lotus match04–07 | 1,607 → 1,611 (+4) | [Selected](b35-s25-selected-report-2026-12-13.txt), [ordinary](b35-s25-baseline-report-2026-12-13.txt), [identity](b35-s25-run-identity-2026-12-13.json) |
| S26 | Wildcard numeric attribute equality | Lotus match03 | 1,611 → 1,612 (+1) | [Selected](b35-s26-selected-report-2026-12-13.txt), [ordinary](b35-s26-baseline-report-2026-12-13.txt), [identity](b35-s26-run-identity-2026-12-13.json) |
| S27 | Sequential position filtering | Lotus match20–23 | 1,612 → 1,616 (+4) | [Selected](b35-s27-selected-report-2026-12-13.txt), [ordinary](b35-s27-baseline-report-2026-12-13.txt), [identity](b35-s27-run-identity-2026-12-13.json) |
| S28 | Sequential numeric attributes | Lotus match24–26 | 1,616 → 1,619 (+3) | [Selected](b35-s28-selected-report-2026-12-13.txt), [ordinary](b35-s28-baseline-report-2026-12-13.txt), [identity](b35-s28-run-identity-2026-12-13.json) |
| S29 | Literal ID matches | Lotus match11 and Microsoft XSLTFunctions_TestOfIdFunction | 1,619 → 1,621 (+2) | [Selected](b35-s29-selected-report-2026-12-13.txt), [ordinary](b35-s29-baseline-report-2026-12-13.txt), [identity](b35-s29-run-identity-2026-12-13.json) |
| S30 | Named child steps after ID | Lotus idkey60 | 1,621 → 1,622 (+1) | [Selected](b35-s30-selected-report-2026-12-13.txt), [ordinary](b35-s30-baseline-report-2026-12-13.txt), [identity](b35-s30-run-identity-2026-12-13.json) |

## Repairs and verification

[C01–C03](b35-c01-c03-run-identity-2026-12-13.json) charged both predicate operands, required element identity for named matches and checked filtered descendant membership. [C04](b35-c04-run-identity-2026-12-13.json) distinguished numeric predicates from Boolean operands. [C05](b35-c05-run-identity-2026-12-13.json) borrowed and charged literal attribute reads. [C06](b35-c06-run-identity-2026-12-13.json) charged string traversal. [C07](b35-c07-run-identity-2026-12-13.json) corrected numeric attribute whitespace and accounting. [C08](b35-c08-run-identity-2026-12-13.json) corrected sequential sibling identity, numeric conversion and charges. Each repair checkpoint preserved both reports.

The review checked all 72 report hashes and both 3,173-case terminal totals for 30 slices and six repair checkpoints. Closing verification passed 617 selected tests, 2,977 runnable workspace tests (105 ignored), repository checks and the official WASM build. Earlier negative tests that covered newly admitted syntax were replaced with positive controls and narrower exclusions. No outstanding gate failure.

## Next action

Start [B36](../breadth-workflow.md#live-b36-register-2026-12-13) with the shared literal-ID descendant-name blocker in Lotus idkey22 and Microsoft TestIdFuncInComplexStruct. The ID/text family in Lotus idkey40–41 also needs separate dispatch scrutiny. Keep numeric priority policy and broader descendant matching outside that objective.
