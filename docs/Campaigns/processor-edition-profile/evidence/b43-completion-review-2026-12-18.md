# B43 completion review, 2026-12-18

**Continue under standing maintainer authorization.** All 30 breadth slices and one separate repair passed. No unresolved regression, provisional blocker or unproductive streak remains. The [register](../breadth-workflow.md#live-b43-register-2026-12-17) records admission boundaries and controls. The selected processor remains crate-private and incomplete. Defaults, public contracts and promotion status are unchanged.

## OASIS XSLT/XPath CD04

Each of the 31 paired runs conserved 3,173 cases per profile. All 62 report hashes matched their recorded identities. Every ordinary report was byte-identical to the [opening baseline](b42-s30-baseline-report-2026-12-17.txt). Compare the [opening](b42-s30-run-identity-2026-12-17.json) and [closing](b43-s30-run-identity-2026-12-18.json) identities.

| Measure | [Selected XSLT 1.0, strict preprocessing](b43-s30-selected-report-2026-12-18.txt) | [Ordinary, modern preprocessing](b43-s30-baseline-report-2026-12-18.txt) |
| --- | ---: | ---: |
| Exact XML comparisons | 1,995 to 2,019 (+24) | 2,472 unchanged |
| Expected-error credits | 146 unchanged | 423 unchanged |
| XML mismatches | 19 unchanged | 48 unchanged |
| Execution failures | 15 unchanged | 49 unchanged |
| Unusable references | 31 to 33 | 70 unchanged |
| Unsupported comparisons | 1 unchanged | 4 unchanged |

Selected FXAR0031 refusals fell from 896 to 870. Initializations rose from 2,101 to 2,127 and successful executions from 2,086 to 2,112. Of 26 newly executing cases, 24 matched exactly. Microsoft Text__78272 and Text__78275 reached the existing unusable-reference classification. Neither received credit. Two principal sources and one supplemental stylesheet remain missing. No fixtures, exclusions or comparison rules changed.

## Per-slice evidence

Cases are Lotus unless marked otherwise. A zero records removal of a named blocker without a new exact match.

| Slice | Cases and change | Exact change | Selected exact |
| --- | --- | ---: | ---: |
| [S1](b43-s01-run-identity-2026-12-18.json) | variable49 — attribute parameter default | +0 | 1,995 |
| [S2](b43-s02-run-identity-2026-12-18.json) | variable49 — parameter alias | +1 | 1,996 |
| [S3](b43-s03-run-identity-2026-12-18.json) | variable26 — global comparison in a conditional | +1 | 1,997 |
| [S4](b43-s04-run-identity-2026-12-18.json) | variable43 — local product of child values | +1 | 1,998 |
| [S5](b43-s05-run-identity-2026-12-18.json) | variable69 — rooted global paths | +0 | 1,998 |
| [S6](b43-s06-run-identity-2026-12-18.json) | variable69 — empty-string comparison | +1 | 1,999 |
| [S7](b43-s07-run-identity-2026-12-18.json) | attribvaltemplate10 and 11 — attribute functions with literal affixes | +2 | 2,001 |
| [S8](b43-s08-run-identity-2026-12-18.json) | variable52 and Microsoft Miscellaneous__84039 — rooted local paths | +0 | 2,001 |
| [S9](b43-s09-run-identity-2026-12-18.json) | Microsoft Miscellaneous__84039 — copy a rooted local selection | +1 | 2,002 |
| [S10](b43-s10-run-identity-2026-12-18.json) | variable52 — pass a rooted path directly to a named template | +0 | 2,002 |
| [S11](b43-s11-run-identity-2026-12-18.json) | select64–66 — local named descendants | +0 | 2,002 |
| [S12](b43-s12-run-identity-2026-12-18.json) | select66 — union of two local selections | +1 | 2,003 |
| [S13](b43-s13-run-identity-2026-12-18.json) | select65 — union with an explicit child axis | +1 | 2,004 |
| [S14](b43-s14-run-identity-2026-12-18.json) | select64 — union with a literal key lookup | +1 | 2,005 |
| [S15](b43-s15-run-identity-2026-12-18.json) | select72 — relative three-step binding | +0 | 2,005 |
| [S16](b43-s16-run-identity-2026-12-18.json) | select72 — count the bound nodes | +0 | 2,005 |
| [S17](b43-s17-run-identity-2026-12-18.json) | select72 — union a selection with itself | +1 | 2,006 |
| [S18](b43-s18-run-identity-2026-12-18.json) | copy26 — repeated copies of descendant selections | +1 | 2,007 |
| [S19](b43-s19-run-identity-2026-12-18.json) | string14 — relative descendant wildcard | +0 | 2,007 |
| [S20](b43-s20-run-identity-2026-12-18.json) | string14 — convert a local selection to a string | +1 | 2,008 |
| [S21](b43-s21-run-identity-2026-12-18.json) | string42, string43 and string107 — global fragment string conversion | +3 | 2,011 |
| [S22](b43-s22-run-identity-2026-12-18.json) | math17 and math18 — numeric conversion of a global fragment | +2 | 2,013 |
| [S23](b43-s23-run-identity-2026-12-18.json) | boolean42 and Microsoft XSLTFunctions_BooleanFunction — Boolean conversion of a global fragment | +2 | 2,015 |
| [S24](b43-s24-run-identity-2026-12-18.json) | math84 — copy a branch selection | +0 | 2,015 |
| [S25](b43-s25-run-identity-2026-12-18.json) | math84 — sum the same nodes | +1 | 2,016 |
| [S26](b43-s26-run-identity-2026-12-18.json) | Microsoft bvt007 and 77622 — large integer priorities, only bvt007 exact | +1 | 2,017 |
| [S27](b43-s27-run-identity-2026-12-18.json) | Microsoft 77622 — high-precision fractional priorities | +1 | 2,018 |
| [S28](b43-s28-run-identity-2026-12-18.json) | Microsoft 78272 and 78275 — preserve whitespace in a root template, unusable references | +0 | 2,018 |
| [S29](b43-s29-run-identity-2026-12-18.json) | Microsoft 77897, 77898 and 77902 — explicit priority on `//*`, only 77902 exact | +1 | 2,019 |
| [S30](b43-s30-run-identity-2026-12-18.json) | namespace32 and namespace34 — qualified root element match | +0 | 2,019 |

## Shared repair and verification

[C01](b43-c01-run-identity-2026-12-18.json) restored pre-allocation byte accounting for concatenation, starts-with and signed integer offsets in attribute values. The original concatenation witness retained 14 UTF-8 bytes while charging zero. Both replays remained byte-identical across the repair.

Focused tests, workspace verification and the official WASM build passed for each recorded run. The final run passed 897 focused and 3,288 workspace tests, with 105 workspace tests ignored. Earlier lint, control-probe and eligibility-test failures were resolved and rerun. The S16 release build was repeated after the previous build released its log handle.

## Next action

Open [B44](../breadth-workflow.md#live-b44-register-2026-12-18). Investigate the remaining namespace32 and namespace34 scalar reads over namespace nodes filtered by URI. Reuse the shared namespace evaluator and verify default and named prefixes, empty selections, identity and resource controls. Keep simplified stylesheet entry for Microsoft 77897 and 77898 and positional iteration in variable52 separate.
