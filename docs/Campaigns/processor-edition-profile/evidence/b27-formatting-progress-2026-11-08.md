# B27 formatting breadth: S17 onward

Status: **S17-S23 complete; B27 active23/30; no provisional blockers**.
The [live register](../breadth-workflow.md) owns scope and persistent counters.
C01 remains closed. Existing thirty-slice authorization applies; no public,
default, architectural or promotion change is made.

## Frontier and S17

Fresh S16 refusal ranking identified106 value starts, including a concrete
formatting cluster. It also found larger template/variable/dispatch families;
the ranking maps unique source filenames and is not an exhaustive semantic count.
S17 targets unchanged numberformat36 with a bounded fixed-decimal operand and
existing default-picture syntax, reusing the shared formatter.

Selected1108->1112 (+4 exact): Lotus/numberformat_numberformat36 and Microsoft
FormatNumberWithPattern.00, FormatNumberWithPattern.000, TestGrpSepr.
InvalidFormatPattern1 moves from unsupported/nonsemantic to an execution-error
credit, reported separately. numberformat45/46 reach x45import; bvt024 reaches
a later instruction. No old exact result regressed. Ordinary2504 is byte-identical.
Focused321/1 ignored; workspace2648/105 ignored. Full gates, both conserved
3173-case replays, WASM and481 source-identity checks pass.

[S17 selected](b27-s17-selected-report-2026-11-08.txt),
[ordinary](b27-s17-baseline-report-2026-11-08.txt),
[identity](b27-s17-run-identity-2026-11-08.json).

## S18 bounded product

The refreshed frontier retains numberformat01/02's direct literal products.
S18 uses exactly one multiplication with bounded numeric literals and the same
picture syntax. Its first probe exposed an explicitly unsupported shared shape:
`1.25 * -2` returns FXRT1007 rather than an incorrect value. The slice was narrowed
to nonnegative right operands; negative RHS is excluded uniformly, including
unspaced spelling. Signed left operands remain admitted. No runtime repair or
new arithmetic semantics were introduced. Parentheses, repeated/mixed operators,
quoted operands, paths/variables and new picture syntax remain excluded.
The refined focused test passes across versions1/2/3 with budget/cancel/reuse
controls. S18 full replay gains exactly numberformat01/02: selected1112->1114,
initialized1164->1166, success1150->1152, initialization failures2006->2004. No
other counters/traces change. Ordinary2504 byte-identical. Focused322/1 ignored,
workspace2649/105 ignored; all gates, WASM and481 source identities pass.

[S18 selected](b27-s18-selected-report-2026-11-08.txt),
[ordinary](b27-s18-baseline-report-2026-11-08.txt),
[identity](b27-s18-run-identity-2026-11-08.json).

## S19 bounded integer quotient

Fresh S18 refusals numberformat37/39 require signed integer division by zero.
S19 admits one division of signed i32 numerator by nonnegative i32 denominator,
keeping all existing picture bounds. No runtime changes. Focused tests pin
finite quotients, infinity signs, NaN, invalid-picture diagnostics and controls.
Full replay gains numberformat37/39 exactly: selected1114->1116,
initialized1166->1168, success1152->1154, initialization failure2004->2002.
No other counters/traces changed. Ordinary2504 byte-identical. Focused323/1 ignored,
workspace2650/105 ignored; all gates, WASM and481 source identities pass.

[S19 selected](b27-s19-selected-report-2026-11-08.txt),
[ordinary](b27-s19-baseline-report-2026-11-08.txt),
[identity](b27-s19-run-identity-2026-11-08.json).

## S20 grouped right literal

Fresh S19 refusal numberformat03 uses a single parenthesized negative right
multiplier. S20 admits one right-hand literal group, leaving bare negative RHS,
left/nested/global groups and arithmetic trees excluded. Shared grouping already
handles this shape; no rewriting, normalization or runtime change was added.
Focused sign/spacing/zero/control tests pass across versions. Full replay gains
exactly numberformat03: selected1116->1117, initialized1168->1169,
success1154->1155, initialization failures2002->2001. No other counters/traces
change. Ordinary2504 byte-identical. Focused324/1 ignored, workspace2651/105
ignored; all repository gates, both conserved replays, WASM and481 identities pass.

[S20 selected](b27-s20-selected-report-2026-11-08.txt),
[ordinary](b27-s20-baseline-report-2026-11-08.txt),
[identity](b27-s20-run-identity-2026-11-08.json).

ADR-0004 review: value admission remains a large existing owner; this tranche
adds only bounded lexical checks for one existing formatter, with a shared
numeric-literal eligibility helper. Evaluation and accounting remain in their
existing owners. The focused format-number test child keeps these cases together.
No new cross-layer dependency or independent ownership seam warrants extraction
in this slice.

## S21-S23 bounded picture composition

Fresh refusal rankings retained unchanged numberformat05/06/string110 (scaling),
numberformat08 (letter affixes), and numberformat04/28 (two subpictures).
Each scope was declared before implementation and retained existing operand
bounds and128-byte picture maximum. All three reuse the existing formatter;
only private admission changes. Scaling is one trailing percent/per-mille marker.
Affixes are ASCII letters around one numeric picture, without scaling. Two
subpictures admit only numeric/sign/parenthesis forms, not arbitrary affixes.
No inferred composition of the three admission alternatives is allowed.

| Slice | Exact movement | Newly exact cases | Focused / workspace passed |
| --- | --- | --- | --- |
| S21 | 1117->1120 (+3) | numberformat05/06, string110 | 325 / 2652 |
| S22 | 1120->1121 (+1) | numberformat08 | 326 / 2653 |
| S23 | 1121->1123 (+2) | numberformat04/28 | 327 / 2654 |

All counts use the unchanged3173-case denominator. Expected-error credits are
unchanged in these three slices. bvt024 advances to a later unsupported value
instruction in S23; no other frontier changes beyond newly exact cases. Ordinary
2504 report is byte-identical after every slice. No old exact result regresses.
Focused runs each ignore1 manual probe; workspace runs each ignore105 probes.
Formatting, Clippy, docs/links, conformance checks, both replays and WASM pass;
all481 source identities match each checkpoint.

| Slice | Selected report | Ordinary report | Identity |
| --- | --- | --- | --- |
| S21 | [selected](b27-s21-selected-report-2026-11-08.txt) | [ordinary](b27-s21-baseline-report-2026-11-08.txt) | [identity](b27-s21-run-identity-2026-11-08.json) |
| S22 | [selected](b27-s22-selected-report-2026-11-08.txt) | [ordinary](b27-s22-baseline-report-2026-11-08.txt) | [identity](b27-s22-run-identity-2026-11-08.json) |
| S23 | [selected](b27-s23-selected-report-2026-11-08.txt) | [ordinary](b27-s23-baseline-report-2026-11-08.txt) | [identity](b27-s23-run-identity-2026-11-08.json) |

S22 and S23 initially had scripted edit assertions miss rustfmt's layout before
source mutation. The zero-test runs following those edit failures are not counted
as validation. Corrected edits were followed by named focused probes and all gates.

ADR-0004 review: the existing value-admission owner is1927 lines; these changes
remain lexical eligibility for one formatter and introduce no semantic evaluator.
The dedicated560-line formatting test module remains cohesive around admission,
shared output behavior and controls. No new ownership seam requires extraction.

## Current checkpoint

S17-S23 added15 exact cases (1108->1123), with one separate expected-error credit
in S17. This latest continuation, S21-S23, added6 exact and no error credits.
Ordinary remains2504/3173. No exact regression or unresolved provisional blocker.
B27 is23/30, with seven authorized slices remaining. S24 is not declared; refresh
the frontier first. No new API/default/profile claim, architecture, authority or
runtime semantics were introduced in these breadth slices. Changes uncommitted.
