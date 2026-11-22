# B29 completion review

Date: 2026-11-12. **30/30 bounded slices complete; accepted for continuation on 2026-11-12.**
Authority: [live register](../breadth-workflow.md),
[ADR-0026](../../../ADR/ADR-0026-evidence-gated-profile-promotion-and-frontier-progress.md).
R0 remains9/9. No default, public API, profile promotion or conformance claim.

## Outcome

- Selected legacy processor / strict preprocessing: **1180→1208/3173 exact (+28)**.
- Ordinary baseline: **2504/3173 (78.92%)**, unchanged. All30 independent
  ordinary reports have one identical SHA256 hash.
- Initialized1233→1263; successful executions1219→1249; initialization
  failures1937→1907. Expected-error credits122, execution failures14 and
  mismatches5 unchanged. Unusable-reference exclusions11→13: Whitespaces91443/91444
  execute but remain uncredited because their references are unusable.
- No unexplained regression or unresolved provisional blocker. C01 was repaired
  and independently replayed before its admission slice resumed.

## Slice movement

| Slices | Bounded family | Exact gain |
| --- | --- | --- |
| S1–S6 | Text-axis counts, qualified child selections |+13|
| S7–S15 | Ancestor/count/string/attribute and positional selections |+4|
| S16–S22 | Conditional positional, numeric and name expressions |+7|
| S23–S30 | Attribute/descendant/text iteration and child-presence values |+4|

The [per-slice table](b29-progress-2026-11-11.md) identifies each changed case,
explicit exclusions, counters, tests and raw reports. No-gain slices S1/S7/S10/
S13/S14/S15/S18/S23/S25/S28/S30 close named guards; none substitutes test counts
for corpus gain. The last two unresolved case shapes are copying (84359) and
result AVT construction (77575); neither was silently admitted.

## Correctness and boundaries

All breadth uses shared compiler/runtime semantics. Focused checks cover
namespace identity/name behavior, effective whitespace views, first-node value
conversion, document/element/attribute/text focus, ordering and duplicate handling,
local versions1/2/3, static branch errors, work limits, cancellation and reuse.
Original corpus inputs, comparisons and profile selection remain unchanged.

[C01](b29-c01-parent-name-correctness-stop-2026-11-12.md) exposed a shared
name(path) comparison defect: it searched any selected node and rejected an
unprefixed node solely because it had a namespace URI. The repair respects the
first selected node and its lexical prefix, preserves complete charged selection,
and passed independent ordinary/selected replay before S19 resumed. No new
ownership model, authority, public contract or default was introduced.

S24's Clippy size trigger prompted extraction of fixed-selector eligibility into
a private helper; shared evaluation stayed unchanged. S26 updated two obsolete
@* iteration refusal assertions to still-excluded @*[1], backed by positive
@*/attribute::* parity. Other-role restrictions remain intact.

## Verification

Every slice passed formatting, Clippy, workspace tests, docs, Markdown links,
corpus provenance/inventory/conformance gates, both full3173 replays and the
official wasm32-unknown-unknown build. Final focused:395 passed/1 ignored;
workspace:2723 passed/105 ignored. Final493 source/script/catalog hashes match.
[Final selected report](b29-s30-selected-report-2026-11-12.txt),
[ordinary report](b29-s30-baseline-report-2026-11-12.txt),
[identity capture](b29-s30-run-identity-2026-11-12.json).

## Recommended disposition

Accept B29 and authorize another bounded batch if desired, beginning with fresh
ranking. Current first-refusal snippets include templates220, variables174,
apply-templates121, output118, sorting108 and numbering100. These are lexical
first-blocker buckets, not promised case gains or complete semantic families.
Iteration is down to18 visible first refusals in this ranking. Reassess the
shared static-sorting and value/conditional frontier before extending another
isolated selector; sorting already blocks position10/select69/copy42. Select a
narrow unchanged-case objective only after auditing its existing shared semantics
and controls. Construction, ownership and other early-stop rules still apply.

The maintainer completed this review by authorizing continuation on 2026-11-12.
B30 scope and count are recorded in the live register.
Changes remain uncommitted; no benchmark or performance claim is made.
