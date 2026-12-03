# B31 completion review

Date: 2026-11-21. **30/30 bounded slices complete; accepted on 2026-12-02.**
Authority: [live register](../breadth-workflow.md#live-b31-register-2026-11-18),
[ADR-0026](../../../ADR/ADR-0026-evidence-gated-profile-promotion-and-frontier-progress.md).
R0 remains 9/9. No new default, API, supported-profile claim or promotion.

## Outcome

- Selected legacy processor / strict preprocessing: **1290 -> 1347 / 3173 exact (+57)**.
- Ordinary baseline: **2504 / 3173 (78.92%)**, unchanged. Final S28, S29 and S30
  ordinary reports are byte-identical. Earlier C02 corrected one diagnostic example;
  ordinary disposition counts did not change.
- Initialized 1348 -> 1405; successful executions 1334 -> 1391;
  initialization failures 1822 -> 1765. Execution failures 14 and mismatches 5 unchanged.
- Expected-error credits 125 -> 127, reported separately from exact outputs.
  C02's classification repair accounts for those credits. No archival expectations changed.
- Direct-DTD frontier 109 -> 110: S25 reached the already-present internal declaration
  in Elements89108's source. DTD policy and authority did not change.
- No unexplained regressions or unresolved provisional campaign blockers.

## Slice movement

The [per-slice progress table](b31-progress-2026-11-18.md) records all 30 objectives,
changed cases, later refusals, verification counts and raw reports.

| Slices | Family | Exact gain |
| --- | --- | --- |
| S1-S3 | Rooted/ancestor values and child-attribute dispatch | +5 |
| S4-S10 | Attribute and explicit-axis patterns/dispatch | +14 |
| S11-S17 | Sibling names, mixed nodes, self axes and qualified patterns | +15 |
| S18-S22 | Source names and context inequalities | +15 |
| S23-S25 | Ancestor-self dispatch and wildcard values | +4 |
| S26-S28 | Bounded formatting composition | +2 |
| S29 | Typed bare-variable child predicates: Lotus variable07 | +1 |
| S30 | Filtered namespace scalars: Lotus namespace142 | +1 |

## Correctness stops and scope

C01-C04 were stopped, reviewed, repaired and verified. Original failure records
and withdrawn candidates remain available. The final [C04 record](b31-c04-variable-predicate-type-stop-2026-11-21.md)
explains the reused typed predicate resolver and the corrected first-party string
fraction expectation. Bare nonnumeric predicates no longer become positions merely
because their string value looks numeric. Numeric proximity and explicit numeric
comparison controls remain covered. No second selected-profile evaluator was added.

S30 only admits count/name/local-name/namespace-uri over the current namespace axis
with one name(.) inequality against a bounded literal. Shared namespace identity,
ordering and scalar evaluation remain authoritative. Position predicates, arbitrary
paths, construction, copying, dispatch and other namespace filters remain outside
this slice. Document/attribute/text focus, default bindings, implicit xml, empty
selections, control ceilings, cancellation and reuse are pinned.

The C04 audit also records the separate variable-rooted selection representation
as a future preflight concern, not newly admitted breadth. No change to that
representation or to explicit comparison semantics is inferred from this repair.

## Verification

Final focused suite: **458 passed, 1 ignored**. Workspace: **2788 passed, 105 ignored**.
Formatting, Clippy with warnings denied, tests, documentation, Markdown links,
unsafe-surface and corpus checks passed. Both full conserved 3173-case replays and
`wasm32-unknown-unknown` workbench build passed. All 495 source/script/catalog hashes
match the final capture. Changes remain uncommitted; nothing was pushed.

- [Selected report](b31-s30-selected-report-2026-11-21.txt)
- [Ordinary report](b31-s30-baseline-report-2026-11-21.txt)
- [Source/run identity](b31-s30-run-identity-2026-11-21.json)

## Recommended disposition

Accept B31 and authorize another bounded batch after a fresh refusal ranking.
Keep the existing early stops and 30-slice review interval. Prefer concrete shared
value/dispatch blockers; do not expand variable-rooted conversion intent or namespace
construction simply because related code is warm. B32 has not started.

## Maintainer disposition — 2026-12-02

Accepted and committed as e9e2d2fe. Proceed with the separately bounded
[compiler consolidation checkpoint](compiler-consolidation-checkpoint-2026-12-02.md)
before another breadth batch. Historical verification results above are unchanged.
