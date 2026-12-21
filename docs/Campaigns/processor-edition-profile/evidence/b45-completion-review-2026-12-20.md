# B45 completion review, 2026-12-20

**Continue under standing maintainer authorization.** The [register](../breadth-workflow.md#live-b45-register-2026-12-18) closes 30 breadth slices and ten separately verified repairs. No unresolved regression, provisional blocker or unproductive streak remains. The selected processor is still incomplete and crate-private. Public contracts, defaults, fixture bytes and comparison rules remain unchanged.

## OASIS XSLT/XPath CD04

All 40 paired runs conserved 3,173 cases per profile. All 80 report hashes matched their run identities. Every ordinary report matched the [opening baseline](b44-s30-baseline-report-2026-12-18.txt) byte for byte. Compare the [opening](b44-s30-run-identity-2026-12-18.json) and [closing](b45-s30-run-identity-2026-12-20.json) identities.

| Measure | [Selected XSLT 1.0, strict preprocessing](b45-s30-selected-report-2026-12-20.txt) | [Ordinary, modern preprocessing](b45-s30-baseline-report-2026-12-20.txt) |
| --- | ---: | ---: |
| Exact XML comparisons | 2,038 → 2,086 (+48) | 2,472 |
| Successful executions | 2,135 → 2,188 | 2,658 |
| Initialization failures | 1,020 → 967 | 463 |
| Execution failures | 15 | 49 |
| Expected-error credits | 146 | 423 |
| XML mismatches | 21 → 26 | 48 |
| Unusable reference results | 34 | 70 |
| Unsupported XML comparisons | 1 | 4 |
| Missing principal sources | 2 | 2 |
| Missing supplemental stylesheets | 1 | 1 |

The selected FXAR0031 unsupported count fell from 847 to 794. Of 53 newly executing cases, five in S06 produced the same punctuation differences as ordinary execution under the [B37 empty-list affix decision](b37-c01-empty-list-affixes-2026-12-14.md). These remain mismatches. Expected errors and missing resources are separate from exact XML matches. These measurements do not establish conformance.

## Selected movement

Each row links to the paired identity. Cases are the removed refusal traces, with the common single occurrence suffix omitted. The original catalog identifiers remain in the register and replay traces.

| Slice | Scope | Cases | Selected exact (change) |
| --- | --- | --- | ---: |
| [S01](b45-s01-run-identity-2026-12-20.json) | US-ASCII XML output | `output_output19` | 2,039 (+1) |
| [S02](b45-s02-run-identity-2026-12-20.json) | Positional match path | `position_position09` | 2,040 (+1) |
| [S03](b45-s03-run-identity-2026-12-20.json) | Implicit CDATA output composition | `output_output46` | 2,041 (+1) |
| [S04](b45-s04-run-identity-2026-12-20.json) | Key match with a child attribute prefix | `idkey_idkey44, idkey_idkey45` | 2,043 (+2) |
| [S05](b45-s05-run-identity-2026-12-20.json) | Key match with a named descendant and child | `idkey_idkey47` | 2,044 (+1) |
| [S06](b45-s06-run-identity-2026-12-20.json) | Multiple-level numbering with affixes | `numbering_numbering31, numbering_numbering33, numbering_numbering37, numbering_numbering39, numbering_numbering40` | 2,044 (+0) |
| [S07](b45-s07-run-identity-2026-12-20.json) | Key match with two equality filters | `idkey_idkey48` | 2,045 (+1) |
| [S08](b45-s08-run-identity-2026-12-20.json) | Copying attributes on literal results | `copy_copy56, copy_copy57, copy_copy58` | 2,048 (+3) |
| [S09](b45-s09-run-identity-2026-12-20.json) | Template match predicate | `Template_MatchPatternVariation8` | 2,049 (+1) |
| [S10](b45-s10-run-identity-2026-12-20.json) | Computed element names and namespace paths | `namespace_namespace52, namespace_namespace53, namespace_namespace54` | 2,052 (+3) |
| [S11](b45-s11-run-identity-2026-12-20.json) | Local temporary-tree copies | `copy_copy03, copy_copy34, copy_copy35` | 2,055 (+3) |
| [S12](b45-s12-run-identity-2026-12-20.json) | Literal element name with computed namespace | `lre_lre19` | 2,056 (+1) |
| [S13](b45-s13-run-identity-2026-12-20.json) | Child path for a computed element name | `namespace_namespace140` | 2,057 (+1) |
| [S14](b45-s14-run-identity-2026-12-20.json) | Text iteration with computed names | `Value-of_ValueOf_ConcatTextNodesIntoSingle` | 2,058 (+1) |
| [S15](b45-s15-run-identity-2026-12-20.json) | Named decimal format with European separators | `FormatNumber_FormatNumberWithDecimalFormatAndEuropeanStandard` | 2,059 (+1) |
| [S16](b45-s16-run-identity-2026-12-20.json) | Zero-digit decimal formats | `FormatNumber_DecimalFormatZeroDigit, FormatNumber_DecimalFormatZeroDigit1, FormatNumber_DecimalFormatZeroDigit2` | 2,062 (+3) |
| [S17](b45-s17-run-identity-2026-12-20.json) | Named infinity and minus sign | `FormatNumber_FormatNumberWithDecimalFormatInfinity` | 2,063 (+1) |
| [S18](b45-s18-run-identity-2026-12-20.json) | Wildcard template namespace copies | `namespace_namespace44, namespace_namespace45, namespace_namespace46` | 2,066 (+3) |
| [S19](b45-s19-run-identity-2026-12-20.json) | Implicit XML DOCTYPE output | `output_output13, output_output15, output_output65` | 2,069 (+3) |
| [S20](b45-s20-run-identity-2026-12-20.json) | Late attribute after a comment or PI | `attribset_attribset35, attribset_attribset36` | 2,071 (+2) |
| [S21](b45-s21-run-identity-2026-12-20.json) | Late attributes after a computed element | `attribset_attribset19, Attributes__78379` | 2,073 (+2) |
| [S22](b45-s22-run-identity-2026-12-20.json) | Leading duplicates with late replacement | `Attributes__78381` | 2,074 (+1) |
| [S23](b45-s23-run-identity-2026-12-20.json) | Child text loop in an attribute | `attribset_attribset25` | 2,075 (+1) |
| [S24](b45-s24-run-identity-2026-12-20.json) | Path-derived attribute names | `attribset_attribset24, attribset_attribset40` | 2,077 (+2) |
| [S25](b45-s25-run-identity-2026-12-20.json) | Text global variable | `Variables__78098, Variables__78101` | 2,079 (+2) |
| [S26](b45-s26-run-identity-2026-12-20.json) | Text parameter defaults | `Variables__78317, Variables__78349` | 2,081 (+2) |
| [S27](b45-s27-run-identity-2026-12-20.json) | Qualified text globals and parameters | `Variables__78097, Variables__78316` | 2,083 (+2) |
| [S28](b45-s28-run-identity-2026-12-20.json) | Comment from a global text variable | `output_output56` | 2,084 (+1) |
| [S29](b45-s29-run-identity-2026-12-20.json) | Forward variable alias to an integer | `Variables__78153` | 2,085 (+1) |
| [S30](b45-s30-run-identity-2026-12-20.json) | Forward parameter alias with overrides | `Variables__78361` | 2,086 (+1) |

## Shared repairs

Each repair preserved both profiles' counters. The register records the focused tests and measurements. Allocation figures describe peak requested scratch during refusal and exclude prebuilt input.

- [C01](b45-c01-run-identity-2026-12-20.json) distinguished actual CDATA sections from literal markers during ASCII encoding.
- [C02](b45-c02-run-identity-2026-12-20.json) restored controlled attribute prefix comparisons.
- [C03](b45-c03-run-identity-2026-12-20.json) charged string traversal in element and attribute comparisons.
- [C04](b45-c04-run-identity-2026-12-20.json) restored first-node string charges for computed element paths.
- [C05](b45-c05-run-identity-2026-12-20.json) deferred temporary attribute ID storage until node admission.
- [C06](b45-c06-run-identity-2026-12-20.json) avoided namespace clones during DOCTYPE lookup.
- [C07](b45-c07-run-identity-2026-12-20.json) shared controlled path reads across computed element and attribute names and namespaces.
- [C08](b45-c08-run-identity-2026-12-20.json) borrowed single-root temporary text after charging the visit.
- [C09](b45-c09-run-identity-2026-12-20.json) checked final comment bytes before delimiter expansion. A prebuilt plain 1 MiB body fell from 6,291,480 to 117 bytes of refusal scratch.
- [C10](b45-c10-run-identity-2026-12-20.json) included the PI target in the same bounded recovery approach. A 1 MiB repeated-delimiter body fell from 3,145,728 to 112 bytes of refusal scratch.

## Verification and next action

All 40 runs passed the focused suite, repository verification and official wasm32-unknown-unknown build. The closing run passed 966 focused tests and 3,381 workspace tests with 105 ignored. Earlier test expectation and lint failures were resolved and rerun.

Open B46 at 0/30. Prioritize Microsoft Variables__78100 (85..138) over broader alias chains or shadowing. Check whether the existing principal-root global path and variable iteration machinery preserves focus, node identity, order, work limits and cancellation for three relative named child steps followed by a single direct dot read in a loop. Exclude parameter overrides, predicates, additional consumers, graph composition and ownership changes.
