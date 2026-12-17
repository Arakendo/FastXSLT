# B38 completion review, 2026-12-16

**Continue under standing maintainer authorization.** All 30 slices and five repairs closed. No unexplained regression, provisional blocker or unproductive streak remains. The [register](../breadth-workflow.md#live-b38-register-2026-12-15) records individual scope, exclusions and results. The selected profile remains incomplete and crate-private. Defaults, API and promotion status are unchanged.

## OASIS XSLT/XPath CD04

From the [B37 closing identity](b37-s30-run-identity-2026-12-15.json) through the [B38 closing identity](b38-s30-run-identity-2026-12-16.json), all 35 ordinary reports matched the B37 baseline byte for byte. Rechecked all 70 report hashes, the 3,173 catalog cases in each report and the corresponding terminal totals in the replay logs.

| Measure | [Selected legacy processor, strict preprocessing](b38-s30-selected-report-2026-12-16.txt) | [Ordinary baseline](b38-s30-baseline-report-2026-12-16.txt) |
| --- | ---: | ---: |
| Exact comparisons | 1,843 to 1,882 (+39) | 2,472 unchanged |
| Expected-error credits | 141 unchanged | 423 unchanged |
| XML mismatches | 18 to 19 | 48 unchanged |
| Execution failures | 15 unchanged | 49 unchanged |
| Unusable reference results | 24 to 26 | 70 unchanged |

Selected FXAR0031 refusals fell from 1,061 to 1,019. Initializations rose from 1,941 to 1,983 and successful executions from 1,926 to 1,968. Of 42 additional successes, 39 matched, two had unusable references (S3 and S29) and one produced the same whitespace mismatch as the ordinary baseline (S16). Its sorted values matched the archive. Normalized non-XML passes rose from 15 to 16 within the exact total. Both profiles still lack two principal sources and one supplemental stylesheet. No expected error or exclusion counts as an exact match.

## Selected movement

Each row links the replay identity. A zero records a cleared blocker with no exact gain.

| Slice | Family and witnesses | Change | Exact |
| --- | --- | ---: | ---: |
| [S1](b38-s01-run-identity-2026-12-15.json) | All attributes on an empty literal element, Lotus copy49 | +1 | 1,844 |
| [S2](b38-s02-run-identity-2026-12-15.json) | HTML versions, Microsoft Output 84304/84305/84312/84313/84626 and AmpersandWithinHtmlAttribute | +6 | 1,850 |
| [S3](b38-s03-run-identity-2026-12-15.json) | Paired HTML identifiers, Lotus output18 and Microsoft Output_DoctypePublicAndSystemAttribute (unusable reference) | +1 | 1,851 |
| [S4](b38-s04-run-identity-2026-12-15.json) | Paired XML identifiers, Lotus output64 and later refusal for output82 | +1 | 1,852 |
| [S5](b38-s05-run-identity-2026-12-15.json) | Local child selections, Lotus boolean85/86 | +2 | 1,854 |
| [S6](b38-s06-run-identity-2026-12-15.json) | Positive local integer, Lotus variable09 and Microsoft Variables_SelectAttributeAndWhitespaceBetweenElement and Variables__78306 | +3 | 1,857 |
| [S7](b38-s07-run-identity-2026-12-15.json) | Named attribute copy, Lotus match27/28 | +2 | 1,859 |
| [S8](b38-s08-run-identity-2026-12-15.json) | Integer comparison, Lotus boolean84 | +1 | 1,860 |
| [S9](b38-s09-run-identity-2026-12-15.json) | Positional sort key, Lotus sort29-31 | +3 | 1,863 |
| [S10](b38-s10-run-identity-2026-12-15.json) | Static contains binding, Lotus variable37 | +1 | 1,864 |
| [S11](b38-s11-run-identity-2026-12-15.json) | Variable sort controls, Lotus sort32-34 | +3 | 1,867 |
| [S12](b38-s12-run-identity-2026-12-15.json) | Variable child-name sort key, Lotus sort35 | +1 | 1,868 |
| [S13](b38-s13-run-identity-2026-12-15.json) | Literal child-name sort key, Lotus sort37 | +1 | 1,869 |
| [S14](b38-s14-run-identity-2026-12-15.json) | Typed ID child thresholds, Lotus idkey37/39 | +2 | 1,871 |
| [S15](b38-s15-run-identity-2026-12-15.json) | Named attribute threshold, Lotus idkey38 | +1 | 1,872 |
| [S16](b38-s16-run-identity-2026-12-15.json) | English language case, Microsoft Sorting__91753 (whitespace mismatch) | +0 | 1,872 |
| [S17](b38-s17-run-identity-2026-12-15.json) | Rooted true predicate, Microsoft Bug85313 and Bug85313_1 moved to bindings | +0 | 1,872 |
| [S18](b38-s18-run-identity-2026-12-15.json) | First element binding, Microsoft Bug85313 and Bug85313_1 | +2 | 1,874 |
| [S19](b38-s19-run-identity-2026-12-15.json) | Descendant bindings, Lotus boolean58/59 and math84 moved to later guards | +0 | 1,874 |
| [S20](b38-s20-run-identity-2026-12-15.json) | Variable literal equality, Lotus boolean58/59 | +2 | 1,876 |
| [S21](b38-s21-run-identity-2026-12-15.json) | Attribute name priority, Lotus conflictres32 | +1 | 1,877 |
| [S22](b38-s22-run-identity-2026-12-15.json) | Attribute presence priority, Lotus conflictres33 | +1 | 1,878 |
| [S23](b38-s23-run-identity-2026-12-16.json) | Rooted descendant match, Lotus match29 | +1 | 1,879 |
| [S24](b38-s24-run-identity-2026-12-16.json) | Local position, Lotus conditional20 and Microsoft 84423/84425 moved to tests | +0 | 1,879 |
| [S25](b38-s25-run-identity-2026-12-16.json) | Local integer in when, Lotus conditional20 | +1 | 1,880 |
| [S26](b38-s26-run-identity-2026-12-16.json) | Literal key copy, Lotus copy30 | +1 | 1,881 |
| [S27](b38-s27-run-identity-2026-12-16.json) | Named child binding, Lotus select11/68 and string56/121, Microsoft Keys 10050, Variables 78164 and LastFuncAppliedToNodesetBoundToVariable moved to later guards | +0 | 1,881 |
| [S28](b38-s28-run-identity-2026-12-16.json) | Explicit relative unions, Microsoft 84683/84694 moved to numbering | +0 | 1,881 |
| [S29](b38-s29-run-identity-2026-12-16.json) | Alphabetic suffix, Microsoft 84683 (unusable reference) | +0 | 1,881 |
| [S30](b38-s30-run-identity-2026-12-16.json) | Roman suffix, Microsoft 84694 | +1 | 1,882 |

## Shared repairs and verification

- [C01](b38-c01-run-identity-2026-12-15.json) restricted node numeric conversion to XML whitespace.
- [C02](b38-c02-run-identity-2026-12-15.json) corrected typed scalar numeric comparison and node conversion.
- [C03](b38-c03-run-identity-2026-12-15.json) restored typed and existential comparisons for variable child-name sort keys.
- [C04](b38-c04-run-identity-2026-12-15.json) corrected numeric attribute matching and charged borrowed source reads.
- [C05](b38-c05-run-identity-2026-12-15.json) preserved Boolean and numeric precedence against literal strings.

Each checkpoint has passing focused, repository, WASM and both replay logs. The final verification passed 716 focused tests and 3,093 runnable workspace tests with 105 ignored. All 599 closing source hashes verified. Earlier failed probes and checks were resolved and rerun, including the S16 function-length check, S21 invalid-pattern classification, S24 significant whitespace in the test stylesheet and S30 test event allowance. No production resource ceiling or comparator changed.

## Next action

Open [B39](../breadth-workflow.md#live-b39-register-2026-12-16) with Lotus string56. It now reaches contains($node,$find) at 478..524 after S27. Review shared conversion, borrowing, scope and charges for two visible variables before admission. This is narrower than string121, whose normalized translation currently expects source nodes, or select11, which requires variable iteration and focus handling. Keep those separate.
