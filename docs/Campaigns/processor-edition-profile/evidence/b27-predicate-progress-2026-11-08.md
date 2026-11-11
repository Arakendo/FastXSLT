# B27 bounded attribute-Boolean iteration — 2026-11-08

[Live register](../breadth-workflow.md) owns declarations and the persistent count.
S24-S26 are complete; B27 is26/30 with four authorized slices remaining. These are private selected
admission changes, not a new evaluator or profile/default/API decision.

| Slice | Unchanged blocker and admitted family | Selected exact | Ordinary exact |
| --- | --- | --- | --- |
| S24 | predicate48: two attribute-string equalities joined by AND |1123→1124|2504 unchanged|
| S25 | predicate56: two to eight attribute-string equalities joined by OR |1124→1125|2504 unchanged|
| S26 | predicate51/55: bounded flat mixed AND/OR equalities |1125→1127|2504 unchanged|

S24/S25 each have one new successful exact execution; S26 has two. Across the
three slices initialized1175→1179, successful1161→1165 and initialization failures
1995→1991; no other counters or frontier traces change. Expected-error
credits remain122. All replay all3173 original cases; ordinary reports are
byte-identical. No previously exact case regressed. No comparison rule, fixture,
resource authority, artifact qualification or unsupported fallback changed.

## Scope and conservation

Named-child iteration only; literal operands remain bounded to128 bytes and
expressions to4096. Wildcard/prefixed names, numeric comparisons, variable/function
operands, further path steps and other instruction roles remain excluded.
Grouping and mixed operators are excluded from S24/S25. S26 separately declares
flat mixed operators; parentheses remain outside that slice.

Tests pin document order and unique occurrence selection even when several terms
match, selected position/size, restored outer focus, missing versus empty
attributes, namespace exclusion, effective whitespace views, declared versions
1/2/3, exact and one-less budgets, active cancellation and subsequent reuse.
The selected graph policy remains the owner independently of local version.

S25 replaces one old unsupported OR witness with a numeric-comparison witness;
S26 similarly replaces the newly admitted mixed-operator witness. The new positive
tests exercise the deliberately admitted cases. No diagnostic/control assertion
was weakened.

## Verification

S24: focused328 passed/1 ignored; workspace2655 passed/105 ignored.
S25: focused329 passed/1 ignored; workspace2656 passed/105 ignored.
S26: focused330 passed/1 ignored; workspace2657 passed/105 ignored.
All passed formatting, Clippy, tests, docs, Markdown links, repository conformance
checks, both full corpus replays and the official WASM build.

- S24: [selected](b27-s24-selected-report-2026-11-08.txt),
  [ordinary](b27-s24-baseline-report-2026-11-08.txt),
  [identity](b27-s24-run-identity-2026-11-08.json).
- S25: [selected](b27-s25-selected-report-2026-11-08.txt),
  [ordinary](b27-s25-baseline-report-2026-11-08.txt),
  [identity](b27-s25-run-identity-2026-11-08.json).

S26's first verification stopped on Clippy documentation markup in the extracted
module. Correcting that markup required restoring repository newline formatting.
These were nonsemantic gate failures; the full rerun passed. All482 source identities
match the final capture; no active processes or provisional blockers remain.


## Cohesion review

S26 moves the three attribute-Boolean admission guards into the88-line private
`value_admission/attribute_predicates.rs`; the parent remains1931 lines and only
re-exports the same restricted admission entry points. The child depends on the
existing lexical helpers, not runtime state. No new semantic evaluator exists.
The1074-line iteration-predicate test owner remains cohesive around iteration
selection, focus and shared control helpers. Further growth in this Boolean
family should consider a private child test module; no public boundary is implied.


S26: [selected](b27-s26-selected-report-2026-11-08.txt),
[ordinary](b27-s26-baseline-report-2026-11-08.txt),
[identity](b27-s26-run-identity-2026-11-08.json).

Re-rank before declaring S27. Four authorized slices remain; grouped Boolean
expressions and adjacent selector roles are not automatically admitted.
