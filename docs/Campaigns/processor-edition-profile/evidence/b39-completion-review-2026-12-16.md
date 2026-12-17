# B39 completion review, 2026-12-16

**Continue under standing maintainer authorization.** All 30 slices and seven shared repairs closed. No unresolved regression, provisional blocker or unproductive streak remains. The [register](../breadth-workflow.md#live-b39-register-2026-12-16) preserves the scope and exclusions for each slice. The selected processor remains incomplete and crate-private. Production defaults, public contracts and promotion status are unchanged.

## OASIS XSLT/XPath CD04

From the [B38 close](b38-s30-run-identity-2026-12-16.json) through the [B39 close](b39-s30-run-identity-2026-12-16.json), all 37 ordinary reports were byte-identical. Rechecked all 74 report hashes and the catalog and terminal totals of 3,173 per replay.

| Measure | [Selected XSLT 1.0, strict preprocessing](b39-s30-selected-report-2026-12-16.txt) | [Ordinary, modern preprocessing](b39-s30-baseline-report-2026-12-16.txt) |
| --- | ---: | ---: |
| Exact comparisons | 1,882 to 1,915 (+33) | 2,472 unchanged |
| Expected-error credits | 141 to 142 | 423 unchanged |
| XML mismatches | 19 unchanged | 48 unchanged |
| Execution failures | 15 unchanged | 49 unchanged |
| Unusable reference results | 26 unchanged | 70 unchanged |
| Unsupported comparisons | 1 unchanged | 4 unchanged |

Selected initializations rose from 1,983 to 2,016 and successful executions from 1,968 to 2,001. Microsoft 91025 reached FXST0008 for a missing select attribute. This accounts for the separate expected-error credit and the decline in uncredited nonsemantic failures from 284 to 283. A zero in the following table means the case advanced to a later guard.

| Run identity | Scope and case movement | Selected exact gain |
| --- | --- | ---: |
| [S01](b39-s01-run-identity-2026-12-16.json) | Variable pair contains, Lotus string56 | +1 |
| [S02](b39-s02-run-identity-2026-12-16.json) | Standalone positional match, Microsoft 91024 and separate error credit 91025 | +1 |
| [S03](b39-s03-run-identity-2026-12-16.json) | Element availability, Microsoft 84170–84173 and ElementAvailFunctionFalseTest | +5 |
| [S04](b39-s04-run-identity-2026-12-16.json) | Normalized variable translation, Lotus string121 | +1 |
| [S05](b39-s05-run-identity-2026-12-16.json) | Element availability, Microsoft ElementAvailFunctionTrueTest | +1 |
| [S06](b39-s06-run-identity-2026-12-16.json) | Function availability, Microsoft 84053, 84054, 84056, 84058 and 84111 | +5 |
| [S07](b39-s07-run-identity-2026-12-16.json) | Named minus sign, Lotus numberformat19 | +1 |
| [S08](b39-s08-run-identity-2026-12-16.json) | Product formatting, Lotus numberformat27 | +1 |
| [S09](b39-s09-run-identity-2026-12-16.json) | Literal sign prefix, Lotus numberformat30 | +1 |
| [S10](b39-s10-run-identity-2026-12-16.json) | Descendant position matches, Lotus match16 | +1 |
| [S11](b39-s11-run-identity-2026-12-16.json) | Local-name filtered copy, Lotus copy46 | +1 |
| [S12](b39-s12-run-identity-2026-12-16.json) | NaN conditions, Lotus math104 and Microsoft 84431 | +2 |
| [S13](b39-s13-run-identity-2026-12-16.json) | Translated prefix condition, Microsoft 84430 | +1 |
| [S14](b39-s14-run-identity-2026-12-16.json) | Local variable iteration, Lotus select11 | +1 |
| [S15](b39-s15-run-identity-2026-12-16.json) | Numeric sort of a variable selection, Lotus sort40 | +1 |
| [S16](b39-s16-run-identity-2026-12-16.json) | Local count passed in three preceding-axis traces | +0 |
| [S17](b39-s17-run-identity-2026-12-16.json) | Preceding text variable predicates reached parameter passing | +0 |
| [S18](b39-s18-run-identity-2026-12-16.json) | Preceding text dispatch, Lotus position79 | +1 |
| [S19](b39-s19-run-identity-2026-12-16.json) | Parameter passing, Lotus position78 and Microsoft TestOfPrecedingAxis | +2 |
| [S20](b39-s20-run-identity-2026-12-16.json) | Indexed reverse and forward navigation, Lotus axes81 | +1 |
| [S21](b39-s21-run-identity-2026-12-16.json) | Child context equality reached sibling indexing in Lotus output25 | +0 |
| [S22](b39-s22-run-identity-2026-12-16.json) | Indexed sibling dispatch, Lotus output25 | +1 |
| [S23](b39-s23-run-identity-2026-12-16.json) | Wildcard copy unions, Lotus copy09 and copy50 | +2 |
| [S24](b39-s24-run-identity-2026-12-16.json) | Negated equality reached recursive arguments in Microsoft 84047 and 84437 | +0 |
| [S25](b39-s25-run-identity-2026-12-16.json) | Constructed countdown arguments, Microsoft 84047 and 84437 | +2 |
| [S26](b39-s26-run-identity-2026-12-16.json) | Presence-filtered wildcard dispatch reached computed elements in Microsoft 89723 | +0 |
| [S27](b39-s27-run-identity-2026-12-16.json) | Rooted first-child positions reached later guards in Microsoft bvt008 and 77809 | +0 |
| [S28](b39-s28-run-identity-2026-12-16.json) | Child descendant dispatch reached attribute copying in Lotus position97 | +0 |
| [S29](b39-s29-run-identity-2026-12-16.json) | Literal-wrapped parameter concat reached the numeric parameter default in Microsoft bvt008 | +0 |
| [S30](b39-s30-run-identity-2026-12-16.json) | Wildcard axis and named child reached parent value selection in Microsoft 77809 | +0 |

## Shared repairs and verification

- [C01](b39-c01-run-identity-2026-12-16.json) keeps borrowed contains operands where possible.
- [C02](b39-c02-run-identity-2026-12-16.json) restores normalized translation for scalar and fragment variables and preserves effective document ownership.
- [C03](b39-c03-run-identity-2026-12-16.json) reserves the known UTF-8 length after charging for a new result node.
- [C04](b39-c04-run-identity-2026-12-16.json) propagates decimal formats to tree variables and messages.
- [C05](b39-c05-run-identity-2026-12-16.json) avoids unnecessary node-ID copies during variable iteration.
- [C06](b39-c06-run-identity-2026-12-16.json) preserves non-XML whitespace in context number conversion.
- [C07](b39-c07-run-identity-2026-12-16.json) compares translated prefixes without constructing the entire translated temporary.

Every checkpoint passed focused tests, repository verification, official WASM build and both conserved replays. The closing run passed 764 focused tests and 3,144 workspace tests with 105 ignored. Earlier probe failures were resolved and rerun, including the S28 test that mistakenly treated an existing wildcard selection as unsupported. No corpus expectation, comparison rule or resource ceiling changed.

## Next action

Open [B40](../breadth-workflow.md#live-b40-register-2026-12-16) with Microsoft 77809 at 2020..2046. Check direct parent string selection through shared XPath for root, child and attribute focus, effective whitespace and resource controls. This is narrower than the repeated document lookup and current-node union refusals. Reassess the separate Microsoft bvt008 numeric parameter default after that replay.
