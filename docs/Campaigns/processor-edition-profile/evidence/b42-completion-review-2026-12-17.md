# B42 completion review, 2026-12-17

**Continue under standing maintainer authorization.** All 30 slices and three shared repairs passed. No unresolved regressions, provisional blockers or unproductive streak remain. See the [register](../breadth-workflow.md#live-b42-register-2026-12-17) for declared limits, diagnostics and controls. The selected profile remains incomplete and crate-private. No public, default or promotion change.

## OASIS XSLT/XPath CD04

All 33 paired replays conserved 3,173 cases per profile. Rechecked 66 report hashes against recorded identities. Every ordinary report was byte-identical to the [opening baseline](b41-s30-baseline-report-2026-12-17.txt). Compare the [opening](b41-s30-run-identity-2026-12-17.json) and [closing](b42-s30-run-identity-2026-12-17.json) identities.

| Measure | [Selected XSLT 1.0, strict preprocessing](b42-s30-selected-report-2026-12-17.txt) | [Ordinary, modern preprocessing](b42-s30-baseline-report-2026-12-17.txt) |
| --- | ---: | ---: |
| Exact XML comparisons | 1,969 to 1,995 (+26) | 2,472 unchanged |
| Expected-error credits | 144 to 146 | 423 unchanged |
| XML mismatches | 19 unchanged | 48 unchanged |
| Execution failures | 15 unchanged | 49 unchanged |
| Unusable references | 31 unchanged | 70 unchanged |
| Unsupported comparisons | 1 unchanged | 4 unchanged |

Selected FXAR0031 refusals fell from 924 to 896. Initializations rose from 2,075 to 2,101 and successful executions from 2,060 to 2,086. Microsoft err106 and Variables__78161 moved from uncredited failures to expected initialization errors for duplicate bindings. Two missing principal sources and one missing supplemental stylesheet remain. No exclusion, comparison rule or archive changed.

## Per-slice evidence

Cases are Lotus unless marked otherwise. A zero records removal of the named blocker with a later refusal still present.

| Slice | Cases and change | Exact change | Selected exact |
| --- | --- | ---: | ---: |
| [S1](b42-s01-run-identity-2026-12-17.json) | numbering86, 92, 93 • numbered attribute | +3 | 1,972 |
| [S2](b42-s02-run-identity-2026-12-17.json) | numbering87 • level any | +1 | 1,973 |
| [S3](b42-s03-run-identity-2026-12-17.json) | numbering88 • paired computed attributes | +1 | 1,974 |
| [S4](b42-s04-run-identity-2026-12-17.json) | numbering89 • named mode after attributes | +0 | 1,974 |
| [S5](b42-s05-run-identity-2026-12-17.json) | numbering89 • computed parent under text match | +1 | 1,975 |
| [S6](b42-s06-run-identity-2026-12-17.json) | string141 • large literal concatenation | +1 | 1,976 |
| [S7](b42-s07-run-identity-2026-12-17.json) | modes15 • wildcard descendant patterns in mode | +0 | 1,976 |
| [S8](b42-s08-run-identity-2026-12-17.json) | modes15 • named descendant dispatch | +1 | 1,977 |
| [S9](b42-s09-run-identity-2026-12-17.json) | variable38 • literal addition | +0 | 1,977 |
| [S10](b42-s10-run-identity-2026-12-17.json) | variable38 • copy of numeric binding | +1 | 1,978 |
| [S11](b42-s11-run-identity-2026-12-17.json) | variable06, 10, 68 and Microsoft err106 • empty local bindings | +2 | 1,980 |
| [S12](b42-s12-run-identity-2026-12-17.json) | variable68 • empty string comparison | +1 | 1,981 |
| [S13](b42-s13-run-identity-2026-12-17.json) | variable50 • wildcard child binding | +0 | 1,981 |
| [S14](b42-s14-run-identity-2026-12-17.json) | variable50 • text descendant iteration | +1 | 1,982 |
| [S15](b42-s15-run-identity-2026-12-17.json) | Microsoft Variables__84036 and variable57–59, 61 • supplied text and comment paths | +1 | 1,983 |
| [S16](b42-s16-run-identity-2026-12-17.json) | variable57–59, 61 • source parameter iteration | +3 | 1,986 |
| [S17](b42-s17-run-identity-2026-12-17.json) | variable61 • numeric context arithmetic | +1 | 1,987 |
| [S18](b42-s18-run-identity-2026-12-17.json) | variable60 • child equality argument, attribute construction still guarded | +0 | 1,987 |
| [S19](b42-s19-run-identity-2026-12-17.json) | variable63 • rooted attribute argument | +0 | 1,987 |
| [S20](b42-s20-run-identity-2026-12-17.json) | variable63 • named parameter iteration | +1 | 1,988 |
| [S21](b42-s21-run-identity-2026-12-17.json) | variable54 • wildcard group | +1 | 1,989 |
| [S22](b42-s22-run-identity-2026-12-17.json) | position94 • caller position and size | +0 | 1,989 |
| [S23](b42-s23-run-identity-2026-12-17.json) | position94 and Microsoft Variables__78161 • child defaults | +1 | 1,990 |
| [S24](b42-s24-run-identity-2026-12-17.json) | variable21 • integer defaults | +1 | 1,991 |
| [S25](b42-s25-run-identity-2026-12-17.json) | select77 • rooted element argument | +0 | 1,991 |
| [S26](b42-s26-run-identity-2026-12-17.json) | select77 • child attribute of a bound node | +1 | 1,992 |
| [S27](b42-s27-run-identity-2026-12-17.json) | variable17 • document element count default | +1 | 1,993 |
| [S28](b42-s28-run-identity-2026-12-17.json) | variable36 • literal substring-before default | +0 | 1,993 |
| [S29](b42-s29-run-identity-2026-12-17.json) | variable36 • typed variable equality | +1 | 1,994 |
| [S30](b42-s30-run-identity-2026-12-17.json) | variable41 • document comment default | +1 | 1,995 |

## Shared repairs and verification

- [C01](b42-c01-run-identity-2026-12-17.json) restored pre-allocation byte accounting for position and size in attributes.
- [C02](b42-c02-run-identity-2026-12-17.json) corrected relative descendant wildcard matches and retained charged traversal.
- [C03](b42-c03-run-identity-2026-12-17.json) preserved the string type of quoted numeric arguments before arithmetic folding.

All repairs were verified separately from breadth. Focused tests, repository gates and the official WASM build passed for every recorded run. The final run passed 867 focused tests and 3,257 workspace tests with 105 workspace tests ignored. Earlier lint and test failures were resolved and rerun, including the S24 witness for C03. The shared compiler and runtime retain ownership of expression lowering, node selection and parameter binding.

## Next action

Open [B43](../breadth-workflow.md#live-b43-register-2026-12-17). Among remaining parameter refusals, Lotus variable49 uses the same attribute default in both wildcard matched and named templates. Verify attribute selection against the current element first, then reassess the later parameter alias separately. Lotus variable23 requires additional recursive string handling and variable60 still reaches attribute construction. Keep both outside this objective.
