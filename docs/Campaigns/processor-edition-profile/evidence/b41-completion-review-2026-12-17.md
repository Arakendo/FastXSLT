# B41 completion review, 2026-12-17

**Continue under standing maintainer authorization.** All 30 slices and five shared corrections closed. No unresolved regression, provisional blocker or unproductive streak remains. See the [register](../breadth-workflow.md#live-b41-register-2026-12-17) for declaration boundaries, controls and exclusions. The selected processor remains crate-private and incomplete. No defaults, public contracts or promotion status changed.

## OASIS XSLT/XPath CD04

All 35 paired replays conserved 3,173 cases per profile. All 70 report hashes were rechecked. Every ordinary report was byte-identical to the [opening report](b40-s30-baseline-report-2026-12-17.txt). Compare [opening](b40-s30-run-identity-2026-12-17.json) and [closing](b41-s30-run-identity-2026-12-17.json) identities.

| Measure | [Selected XSLT 1.0, strict preprocessing](b41-s30-selected-report-2026-12-17.txt) | [Ordinary, modern preprocessing](b41-s30-baseline-report-2026-12-17.txt) |
| --- | ---: | ---: |
| Exact XML comparisons | 1,935 to 1,969 (+34) | 2,472 unchanged |
| Expected-error credits | 144 unchanged | 423 unchanged |
| XML mismatches | 19 unchanged | 48 unchanged |
| Execution failures | 15 unchanged | 49 unchanged |
| Unusable references | 26 to 31 | 70 unchanged |
| Unsupported comparisons | 1 unchanged | 4 unchanged |

Selected unsupported FXAR0031 refusals fell from 963 to 924. Initializations rose from 2,036 to 2,075 and successful executions from 2,021 to 2,060. The five additional unusable references are Microsoft Whitespaces 91422, 91423, 91425 and 91428 and Attributes 78372. All five already had this ordinary disposition. No comparison rules or archival expectations changed. Two missing principal sources and one missing supplemental stylesheet remain separate from semantic failures.

## Per-slice evidence

| Run | Witness and change | Exact change | Selected exact |
| --- | --- | ---: | ---: |
| [S01](b41-s01-run-identity-2026-12-17.json) | Lotus copy25, named attribute dispatch union | +1 | 1,936 |
| [S02](b41-s02-run-identity-2026-12-17.json) | Lotus axes92, sibling and ancestor union | +1 | 1,937 |
| [S03](b41-s03-run-identity-2026-12-17.json) | Lotus copy51, qualified descendant dispatch reached namespace iteration | +0 | 1,937 |
| [S04](b41-s04-run-identity-2026-12-17.json) | Lotus axes120, mixed self and child union reached computed names | +0 | 1,937 |
| [S05](b41-s05-run-identity-2026-12-17.json) | Lotus select04, filtered child and attribute union | +0 | 1,937 |
| [S06](b41-s06-run-identity-2026-12-17.json) | Lotus select04, descendant attribute presence | +0 | 1,937 |
| [S07](b41-s07-run-identity-2026-12-17.json) | Lotus select04, wildcard descendant union | +0 | 1,937 |
| [S08](b41-s08-run-identity-2026-12-17.json) | Lotus select04, parent step with descendant union | +1 | 1,938 |
| [S09](b41-s09-run-identity-2026-12-17.json) | Microsoft Whitespaces 91421–91428, global xml:space | +0 | 1,938 |
| [S10](b41-s10-run-identity-2026-12-17.json) | Microsoft Whitespaces 91421–91428, document string value | +0 | 1,938 |
| [S11](b41-s11-run-identity-2026-12-17.json) | Microsoft Whitespaces 91421–91428, comment and PI selection | +0 | 1,938 |
| [S12](b41-s12-run-identity-2026-12-17.json) | Microsoft Whitespaces 91421, 91424, 91426, 91427 exact after xml:space attribute reads, four unusable references | +4 | 1,942 |
| [S13](b41-s13-run-identity-2026-12-17.json) | Lotus idkey32 and idkey33, three-step key and sibling value | +0 | 1,942 |
| [S14](b41-s14-run-identity-2026-12-17.json) | Lotus idkey32 and idkey33, paired numeric sorts | +2 | 1,944 |
| [S15](b41-s15-run-identity-2026-12-17.json) | Lotus copy51, namespace sorting and copying | +1 | 1,945 |
| [S16](b41-s16-run-identity-2026-12-17.json) | Lotus axes59, sorted namespace prefix elements | +1 | 1,946 |
| [S17](b41-s17-run-identity-2026-12-17.json) | Lotus axes62, named namespace selection | +1 | 1,947 |
| [S18](b41-s18-run-identity-2026-12-17.json) | Lotus namespace127 and namespace128, explicit attribute namespace | +2 | 1,949 |
| [S19](b41-s19-run-identity-2026-12-17.json) | Lotus namespace130, namespace131 and namespace134, prefixed attribute overrides | +3 | 1,952 |
| [S20](b41-s20-run-identity-2026-12-17.json) | Lotus namespace132, in-scope attribute binding | +1 | 1,953 |
| [S21](b41-s21-run-identity-2026-12-17.json) | Lotus namespace01 and namespace17 and Microsoft 78367 and 78368, literal element attributes | +4 | 1,957 |
| [S22](b41-s22-run-identity-2026-12-17.json) | Lotus namespace117, explicit URI on prefixed attribute. Microsoft 78372 reached an unusable reference | +1 | 1,958 |
| [S23](b41-s23-run-identity-2026-12-17.json) | Microsoft 78375, prefixed computed parent | +1 | 1,959 |
| [S24](b41-s24-run-identity-2026-12-17.json) | Lotus output84 and Microsoft Attribute_HandCreatedXmlNamespace, implicit XML binding | +2 | 1,961 |
| [S25](b41-s25-run-identity-2026-12-17.json) | Lotus attribset13 and attribset14, plain and namespaced attribute pair | +2 | 1,963 |
| [S26](b41-s26-run-identity-2026-12-17.json) | Microsoft 89605 and 89705, descendant focus element names | +2 | 1,965 |
| [S27](b41-s27-run-identity-2026-12-17.json) | Lotus axes68, wildcard match with nested namespace focus | +1 | 1,966 |
| [S28](b41-s28-run-identity-2026-12-17.json) | Lotus math103, negated numeric path union | +1 | 1,967 |
| [S29](b41-s29-run-identity-2026-12-17.json) | Lotus copy18, named attribute union | +1 | 1,968 |
| [S30](b41-s30-run-identity-2026-12-17.json) | Lotus copy39, attribute copy followed by child dispatch | +1 | 1,969 |

## Corrections and verification

- [C01](b41-c01-run-identity-2026-12-17.json) separated source node selection and string conversion for temporary construction.
- [C02](b41-c02-run-identity-2026-12-17.json) moved parentless node admission ahead of payload construction.
- [C03](b41-c03-run-identity-2026-12-17.json) delayed global literal concatenation until admission.
- [C04](b41-c04-run-identity-2026-12-17.json) charged namespace sort key copies before retention.
- [C05](b41-c05-run-identity-2026-12-17.json) corrected implicit xml and default namespace expansion for computed elements without overrides. The two original failures and the explicit override control now pass.

Focused, repository and official WASM gates passed on every recorded run. Earlier build and lint failures were resolved before recording their slices. Closing verification passed 834 focused tests and 3,223 workspace tests with 105 workspace tests ignored. The shared compiler and runtime retain ownership of lowering, sorting, namespace fixup and copying. Selected eligibility remains private. The S26 focus helper separates eligibility from constructor lowering after a function-size lint.

## Next action

Open [B42](../breadth-workflow.md#live-b42-register-2026-12-17) at 0/30. Re-ranking found a repeated single-level numbering constructor in Lotus numbering86, numbering92 and numbering93. Check static prefixed from-pattern resolution, source focus and attribute value controls first. Keep level any, additional attributes, format and value expressions separate. The mixed axes120 case still needs a separate focus proof.
