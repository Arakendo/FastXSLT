# B46 completion review, 2026-12-21

**Continue under standing maintainer authorization.** The [register](../breadth-workflow.md#live-b46-register-2026-12-20) closes 30 breadth slices and three separate resource repairs. Selected coverage gained 35 exact matches. No unexplained regression, provisional blocker or unproductive streak remains. The selected profile remains incomplete and crate-private. No defaults, public contracts, fixtures or comparisons changed.

## OASIS XSLT/XPath CD04

The 33 paired replays each accounted for 3,173 cases per profile. All 66 report hashes matched their recorded identities. Every ordinary report matched the [opening baseline](b45-s30-baseline-report-2026-12-20.txt) byte for byte. Compare the [opening](b45-s30-run-identity-2026-12-20.json) and [closing](b46-s30-run-identity-2026-12-21.json) identities.

| Measure | [Selected legacy processor, strict 1.0 preprocessing](b46-s30-selected-report-2026-12-21.txt) | [Ordinary, modern preprocessing](b46-s30-baseline-report-2026-12-21.txt) |
| --- | ---: | ---: |
| Exact XML comparisons | 2,086 → 2,121 | 2,472 |
| Successful executions | 2,188 → 2,223 | 2,658 |
| Initialization failures | 967 → 932 | 463 |
| Execution failures | 15 | 49 |
| Expected-error credits | 146 | 423 |
| XML mismatches | 26 | 48 |
| Unusable reference results | 34 | 70 |
| Unsupported XML comparisons | 1 | 4 |
| Missing principal sources | 2 | 2 |
| Missing supplemental stylesheets | 1 | 1 |

Selected FXAR0031 unsupported initializations fell from 794 to 759. The 35 cases leaving that disposition became exact XML matches. No new refusal traces appeared. S20's bounded DOCTYPE pass is included once in the XML total. Expected errors and unavailable resources remain separate. These are archival comparisons, not a conformance claim.

## Selected movement

Each slice links to its paired replay identity. The case column omits the vendor path and single occurrence suffix.

| Slice | Scope | Cases | Selected exact (change) |
| --- | --- | --- | ---: |
| [S01](b46-s01-run-identity-2026-12-21.json) | Three-step global path and loop focus | `Variables__78100` | 2,087 (+1) |
| [S02](b46-s02-run-identity-2026-12-21.json) | First child node string in that loop | `Variables__78111` | 2,088 (+1) |
| [S03](b46-s03-run-identity-2026-12-21.json) | Qualified global bindings and iteration | `Variables__78112`, `Variables__78115` | 2,090 (+2) |
| [S04](b46-s04-run-identity-2026-12-21.json) | Text global shadowing in matched rules | `Variables__78132`, `Variables__78137` | 2,092 (+2) |
| [S05](b46-s05-run-identity-2026-12-21.json) | Local text variable and child-path AVTs | `attribvaltemplate_attribvaltemplate02` | 2,093 (+1) |
| [S06](b46-s06-run-identity-2026-12-21.json) | Text global before root dispatch | `Variables__78305` | 2,094 (+1) |
| [S07](b46-s07-run-identity-2026-12-21.json) | Global text and child-path AVTs | `AVTs__77536` | 2,095 (+1) |
| [S08](b46-s08-run-identity-2026-12-21.json) | Middle-position condition | `position_position27` | 2,096 (+1) |
| [S09](b46-s09-run-identity-2026-12-21.json) | Local iteration text-tree read | `variable_variable15` | 2,097 (+1) |
| [S10](b46-s10-run-identity-2026-12-21.json) | Filtered global child path | `select_select10` | 2,098 (+1) |
| [S11](b46-s11-run-identity-2026-12-21.json) | Ignored foreign XML output attribute | `Elements_ValidAttribute` | 2,099 (+1) |
| [S12](b46-s12-run-identity-2026-12-21.json) | Paired local namespace exclusions | `lre_lre04`, `lre_lre17` | 2,101 (+2) |
| [S13](b46-s13-run-identity-2026-12-21.json) | Public-only inferred XML output | `output_output14` | 2,102 (+1) |
| [S14](b46-s14-run-identity-2026-12-21.json) | Composite path AVT | `AVTs__77570` | 2,103 (+1) |
| [S15](b46-s15-run-identity-2026-12-21.json) | Matched element name constructor | `Elements__89723` | 2,104 (+1) |
| [S16](b46-s16-run-identity-2026-12-21.json) | Literal temporary tree string read | `variable_variable03` | 2,105 (+1) |
| [S17](b46-s17-run-identity-2026-12-21.json) | Required namespace bindings on descendants | `lre_lre15`, `lre_lre18` | 2,107 (+2) |
| [S18](b46-s18-run-identity-2026-12-21.json) | Unused local default exclusion | `lre_lre23` | 2,108 (+1) |
| [S19](b46-s19-run-identity-2026-12-21.json) | Significant text before an HTML-named element | `BVTs_bvt065` | 2,109 (+1) |
| [S20](b46-s20-run-identity-2026-12-21.json) | Preserved whitespace before foreign html | `BVTs_bvt066` | 2,110 (+1) |
| [S21](b46-s21-run-identity-2026-12-21.json) | Required local default binding | `lre_lre03` | 2,111 (+1) |
| [S22](b46-s22-run-identity-2026-12-21.json) | Standalone root default exclusions | `lre_lre02`, `lre_lre22` | 2,113 (+2) |
| [S23](b46-s23-run-identity-2026-12-21.json) | Computed attribute from a source attribute | `Elements_Element_ElementWithEmptyElementTag` | 2,114 (+1) |
| [S24](b46-s24-run-identity-2026-12-21.json) | Empty explicitly namespaced attribute | `Attributes_AttrNameBeginsWithXml` | 2,115 (+1) |
| [S25](b46-s25-run-identity-2026-12-21.json) | Escaping in text-built attributes | `Text__83979` | 2,116 (+1) |
| [S26](b46-s26-run-identity-2026-12-21.json) | Excluded prefixes required by nested computed names | `namespace_namespace89` | 2,117 (+1) |
| [S27](b46-s27-run-identity-2026-12-21.json) | Distinct child attribute namespace | `namespace_namespace18` | 2,118 (+1) |
| [S28](b46-s28-run-identity-2026-12-21.json) | Local extension URI exclusion | `lre_lre21` | 2,119 (+1) |
| [S29](b46-s29-run-identity-2026-12-21.json) | Standalone extension URI exclusion | `lre_lre20` | 2,120 (+1) |
| [S30](b46-s30-run-identity-2026-12-21.json) | Empty HTML version for named root copy | `Output__84306` | 2,121 (+1) |

## Shared repairs

All three repairs left both reports byte-identical to the preceding slice. Allocation observations exclude prebuilt inputs and measure allocator requests rather than process memory.

- [C01](b46-c01-run-identity-2026-12-21.json) borrowed a variable prefix until charged append. Peak refusal scratch for a 1 MiB prefix fell from 1,048,692 to 116 bytes.
- [C02](b46-c02-run-identity-2026-12-21.json) appended borrowed fragments while constructing temporary text trees. Single-child peak requests for 1 MiB fell from 2,097,184 to 1,048,720 bytes.
- [C03](b46-c03-run-identity-2026-12-21.json) charged copied source attributes before allocation. A one-byte budget rejected both 1 KiB and 1 MiB values with 498 bytes peak and zero retained. PI targets retained their single charge.

## Verification and next action

All 33 runs passed focused tests, repository verification and the official wasm32-unknown-unknown build. S30 passed 999 focused and 3,417 workspace tests with 105 ignored in the workspace. Earlier test and lint failures were corrected and rerun.

Open B47 at 0/30. Prioritize Lotus output102 at 24..194 over mixed output declarations. Check a standalone XML stylesheet where the excluded default URI also qualifies an unprefixed CDATA target and a required literal prefix. Verify exact serialized bytes and binding scope independently of XML comparison. Keep graph composition, rebinding, dynamic content and general output recovery outside this objective.
