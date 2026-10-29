# B17 completion review: bounded values and node dispatch

Maintainer approved B17 and continuation on 2026-10-27.

Historical status: **10/10 complete; stopped for maintainer review**. No S11.
Selected legacy processor / strict preprocessing: **780 -> 814 / 3,173 exact (+34)**.
Ordinary declaration-driven / modern preprocessing: **2,504 / 3,173 (78.92%), unchanged**.
R0 remains 9/9 closed. No defaults, public API, supported-profile claim or promotion changed.

## Slice results

| Slice | Bounded semantic family | Gain | Selected exact |
| --- | --- | --- | --- |
| S1 | Simple node-kind match patterns | +8 | 788 |
| S2 | Two source-free short-circuit forms | +2 | 790 |
| S3 | Named-child source sums, optional named attribute | +5 | 795 |
| S4 | Direct child-kind apply-template selectors | +3 | 798 |
| S5 | Direct child-kind iteration | +2 | 800 |
| S6 | Name introspection over named child-path attributes | +1 | 801 |
| S7 | Explicit single child-axis element dispatch | +2 | 803 |
| S8 | Terminal wildcard attribute counts | +2 | 805 |
| S9 | Single descendant/descendant-or-self element dispatch | +6 | 811 |
| S10 | Single self-axis element dispatch | +3 | 814 |

The [progress record](b17-progress-2026-10-26.md) preserves each preimplementation
scope, exclusions, stop condition, results and raw report links. This continuation
completed S7-S10 (+13): axes04/22, position53/54, axes05/06/24/26/27,
position95, axes12/40/42. S9's extra position95 gain was earned by full replay,
not inferred from the initial five-case frontier.

## Correctness and dispositions

Across B17, initialized 824 -> 858, successful 813 -> 847, initialization
failures 2,346 -> 2,312 and exact matches 780 -> 814. These are the only changed
selected counters. Mismatches 2, execution failures 11 and expected-error credits
118 remain unchanged. Every replay conserves 3,173 cases. Every B17 ordinary
report is byte-identical to the final ordinary report. No fixture, comparison,
exclusion or expected-error credit changes; no unexplained regression.

Three approved correctness repairs closed separately and consumed no slices:

- [C01](b17-c01-repair-2026-10-26.md): temporary node-kind matching and explicit
  unsupported classification for source-only selection under temporary focus.
- [C02](b17-c02-repair-2026-10-27.md): preserve lexical token boundaries in the
  existing two-form short-circuit folder.
- [C03](b17-c03-repair-2026-10-27.md): XML-only numeric-string whitespace in source sums.

No unresolved provisional blocker or architectural seam remains. Earlier failing
witnesses and stop reports remain historical; approved repair tests are active.
S9 updated the obsolete S7 descendant::* refusal control to the still-excluded
predicate form; positive tests cover the admitted expression. This did not
relax diagnostics or controls. Unsupported remains valid outside each slice.

## Verification and ownership

Every completed slice ran focused controls, full selected and ordinary replays,
repository gates and official WASM. Final results: **143 focused passed, 1 ignored;
2,458 workspace passed, 105 ignored**. Formatting, Clippy, docs, links, corpus
inventory/provenance and unsafe-surface checks pass. The official
wasm32-unknown-unknown build passes. No competitive performance claim is made.

- [Final selected report](b17-s10-selected-report-2026-10-27.txt)
- [Final ordinary report](b17-s10-baseline-report-2026-10-27.txt)
- [Final source/toolchain identity](b17-s10-run-identity-2026-10-27.json)

Admission changes reuse the shared compiler, selector, name/count/sum evaluators,
focus and template dispatcher. No new evaluator, node owner, cache, authority,
public selector or default was introduced. Controls pin empty/multiple selections,
document order, element vs document/text context, position/size, modes,
exact/one-short work limits, cancellation and recovery. The private pattern test
module remains one related semantic/control test owner (665 lines); source sum
and source attribute tests have separate private owners. No runtime decomposition
or ownership revision was required under ADR-0004.

## Recommendation

Accept B17 and authorize another bounded batch after review. Re-rank before its
first slice: current first-refusal counts are value-of 245, template 217,
apply-templates 216, variable 166 and for-each 124. These counts are not expected
case gains. Inspect complete unchanged cases and dependency requirements before
choosing another dispatch axis or value family; do not continue axes simply
because the admission code is warm. Preserve all early-stop rules.

Changes remain uncommitted. This review does not authorize a new batch or promotion.
