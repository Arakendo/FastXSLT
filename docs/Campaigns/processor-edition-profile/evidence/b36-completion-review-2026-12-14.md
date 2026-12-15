# B36 completion review, 2026-12-14

**Continue under standing maintainer authorization.** All 30 slices and four separate repairs closed. No unresolved regression, provisional blocker or unproductive streak remains. The [register](../breadth-workflow.md#live-b36-register-2026-12-13) records the scope, individual witnesses and checks. There is no change to defaults, public selection, authority or promotion status.

## OASIS XSLT/XPath CD04 results

The crate-private selected legacy processor with strict XSLT 1.0 preprocessing gained **72 exact XML matches** across the same 3,173 cases, from [1,622](b35-s30-selected-report-2026-12-13.txt) to [1,694](b36-s30-selected-report-2026-12-14.txt). Initializations rose from 1,696 to 1,782 and successful executions from 1,681 to 1,767. FXAR0031 unsupported refusals fell from 1,310 to 1,222. Two cases instead reached explicit DTD and template pattern refusals (Microsoft Keys 91836 and ConflictResolution 77881).

Of the 86 additional successful executions, ten became visible mismatches, three reached unusable references and one reached a discretionary exclusion. Mismatches rose from six to 16. Lotus idkey22 retained a strict-preprocessing whitespace difference. Seven Lotus numbering cases differ on E23 empty lists. Two Microsoft node-set cases expose E24 recovery. Lotus numbering79 executes but remains excluded under the existing discretionary policy. The 15 execution failures and 138 expected-error credits were unchanged. No additional credit for those outcomes, 14 normalized non-XML passes or two wrapped-text passes.

The ordinary declaration-driven processor with modern preprocessing went from [2,497](b35-s30-baseline-report-2026-12-13.txt) to [2,493](b36-s30-baseline-report-2026-12-14.txt) exact. C02 alone changed this report. The approved [E24 correction](../breadth-workflow.md#b36-c02-closed-2026-12-14) explains the four new archival mismatches (Microsoft Number_NaNOrInvalidValue, Number_ValueAsNodesetTest1 and Number_ValueAsEmptyNodeset, plus Lotus numbering17). Original expectations and comparison rules are unchanged.

## Slice results

| Slice | Bounded family | Exact gain | Selected exact |
| --- | --- | ---: | ---: |
| [S1](b36-s01-selected-report-2026-12-13.txt) | Literal ID descendant patterns | +0 | 1,622 |
| [S2](b36-s02-selected-report-2026-12-13.txt) | Literal ID child dispatch | +0 | 1,622 |
| [S3](b36-s03-selected-report-2026-12-13.txt) | Three-arm ID dispatch | +1 | 1,623 |
| [S4](b36-s04-selected-report-2026-12-13.txt) | Key lookup descendants | +2 | 1,625 |
| [S5](b36-s05-selected-report-2026-12-13.txt) | Static key patterns | +0 | 1,625 |
| [S6](b36-s06-selected-report-2026-12-13.txt) | Literal key dispatch | +1 | 1,626 |
| [S7](b36-s07-selected-report-2026-12-13.txt) | Typed ID text patterns | +0 | 1,626 |
| [S8](b36-s08-selected-report-2026-12-13.txt) | Descendant text dispatch | +2 | 1,628 |
| [S9](b36-s09-selected-report-2026-12-13.txt) | Key match unions | +1 | 1,629 |
| [S10](b36-s10-selected-report-2026-12-13.txt) | Implicit any-level count | +2 | 1,631 |
| [S11](b36-s11-selected-report-2026-12-13.txt) | Any-level boundaries | +3 | 1,634 |
| [S12](b36-s12-selected-report-2026-12-13.txt) | Named any-level counts | +1 | 1,635 |
| [S13](b36-s13-selected-report-2026-12-14.txt) | Context number values | +1 | 1,636 |
| [S14](b36-s14-selected-report-2026-12-14.txt) | Multiple numbering lineage | +8 | 1,644 |
| [S15](b36-s15-selected-report-2026-12-14.txt) | Decimal separator reuse | +4 | 1,648 |
| [S16](b36-s16-selected-report-2026-12-14.txt) | Attribute-filtered counts | +5 | 1,653 |
| [S17](b36-s17-selected-report-2026-12-14.txt) | Short decimal priorities | +10 | 1,663 |
| [S18](b36-s18-selected-report-2026-12-14.txt) | Trailing decimal points | +1 | 1,664 |
| [S19](b36-s19-selected-report-2026-12-14.txt) | Qualified copy unions | +3 | 1,667 |
| [S20](b36-s20-selected-report-2026-12-14.txt) | Two-step qualified copies | +1 | 1,668 |
| [S21](b36-s21-selected-report-2026-12-14.txt) | Longer decimal priorities | +4 | 1,672 |
| [S22](b36-s22-selected-report-2026-12-14.txt) | Three-name relative match paths | +3 | 1,675 |
| [S23](b36-s23-selected-report-2026-12-14.txt) | Static number grouping | +5 | 1,680 |
| [S24](b36-s24-selected-report-2026-12-14.txt) | Uppercase alphabetic and Roman tokens | +2 | 1,682 |
| [S25](b36-s25-selected-report-2026-12-14.txt) | Parent-qualified multiple counts | +1 | 1,683 |
| [S26](b36-s26-selected-report-2026-12-14.txt) | Rooted namespace wildcard dispatch | +3 | 1,686 |
| [S27](b36-s27-selected-report-2026-12-14.txt) | Bound QName modes | +5 | 1,691 |
| [S28](b36-s28-selected-report-2026-12-14.txt) | Sibling position modulo counts | +2 | 1,693 |
| [S29](b36-s29-selected-report-2026-12-14.txt) | Named child number values | +0 | 1,693 |
| [S30](b36-s30-selected-report-2026-12-14.txt) | Two-token any-level formats | +1 | 1,694 |

## Repairs and verification

- [C01](b36-c01-run-identity-2026-12-13.json) confined element matches to elements when attributes have the same name.
- [C02](b36-c02-run-identity-2026-12-14.json) converted explicit legacy number values before recovery and formatting.
- [C03](b36-c03-run-identity-2026-12-14.json) repaired fixed-depth matching of three-name relative patterns with descendant separators.
- [C04](b36-c04-run-identity-2026-12-14.json) preserved child-name lookup for bare floating-point spellings in legacy number values.

All 68 recorded report hashes matched across 34 checkpoints. Both profiles accounted for 3,173 terminal dispositions at every checkpoint. The [closing run](b36-s30-run-identity-2026-12-14.json) verified 591 source inputs, 645 selected tests, 3,008 runnable workspace tests (105 ignored), repository gates and the official WASM build. Prior refusal tests for now-admitted behavior retain adjacent exclusions. The dispatcher length warning was resolved with a private import. No outstanding gate failure.

## Next action

Start [B37](../breadth-workflow.md#live-b37-register-2026-12-14) with Lotus numbering32. The closing replay still refuses numbering31–46. The unadorned mixed alphabetic token list in numbering32 exercises separator and final-token reuse without depending on punctuation around empty lists. Keep outer punctuation, language choices and dynamic formats separate. Broader variable, element construction and output families require more dependencies.
