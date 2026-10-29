# B18 completion review: bounded numeric values and source axes

Status: **10/10 complete; stopped for maintainer review**. No S11.
Selected legacy processor / strict preprocessing: **814 -> 840 / 3,173 exact (+26)**.
Ordinary declaration-driven / modern preprocessing: **2,504 / 3,173 (78.92%), unchanged**.
R0 remains 9/9 closed. No defaults, public API, promotion or conformance claim changed.

## Slice results

| Slice | Bounded semantic family | Gain | Selected exact |
| --- | --- | --- | --- |
| S1 | Relative descendant-comment counts | +1 | 815 |
| S2 | Nonnumeric number-call equality | +2 | 817 |
| S3 | Bounded NaN arithmetic composition | +5 | 822 |
| S4 | Bounded NaN integral functions | +1 | 823 |
| S5 | Single parent-axis element dispatch | +3 | 826 |
| S6 | Single sibling-axis element dispatch | +4 | 830 |
| S7 | Single ancestor/ancestor-or-self element dispatch | +2 | 832 |
| S8 | Single following/preceding element dispatch | +4 | 836 |
| S9 | Single sibling-axis element iteration | +2 | 838 |
| S10 | First preceding-node named-attribute reads | +2 | 840 |

The [progress record](b18-progress-2026-10-27.md) preserves preimplementation
scope, exclusions, test outcomes and each full report. This continuation finished
S7-S10 (+10): axes01/02, axes07/08/29/31, axes69/74 and axes114/115.

## Dispositions and blockers

Across B18, initialized 858 -> 884, successful executions 847 -> 873,
initialization failures 2,312 -> 2,286 and exact matches 814 -> 840. These are the
only changed selected counters. Mismatches 2, execution failures 11 and
expected-error credits 118 stayed unchanged. All ten ordinary report files are
byte-identical to the final ordinary report. Each replay conserves 3,173 cases;
no fixture, comparison, exclusion or expected-error-credit changes.

No unexplained regressions, provisional blockers or architectural seams remain.
Every slice earned corpus cases; no no-gain streak. Unsupported remains explicit.
Numeric slices require the existing shared folder to confirm the result; special
lexicals such as the quoted string NaN remain outside this bounded composition
surface. A preflight positive expectation for that literal was corrected to an
explicit refusal without broadening conversion semantics. Ordinary nonnumeric
alphabetic text supplies the admitted witnesses. No failed semantic witness was
hidden or credited as exact output.

Obsolete earlier refusal assertions were replaced with still-excluded predicate
or composition forms when later slices deliberately admitted the original form.
Positive controls pin each newly admitted expression. Generic axis predicates,
extra composed paths, prefixed selection grammar and general source arithmetic
remain excluded. S10 admits only the named reverse-axis [1] attribute forms and
explicitly distinguishes nearest-axis from document-first predicate placement.

## Verification and ownership

Every slice ran focused tests, complete selected and ordinary replays, repository
gates and official WASM. Final: **153 focused passed, 1 ignored; 2,468 workspace
passed, 105 ignored**. Formatting, Clippy, docs, links, corpus inventory/provenance,
unsafe-surface checks and wasm32-unknown-unknown build pass. No host performance
claim is inferred from these correctness runs.

- [Final selected report](b18-s10-selected-report-2026-10-27.txt)
- [Final ordinary report](b18-s10-baseline-report-2026-10-27.txt)
- [Final source/toolchain identity](b18-s10-run-identity-2026-10-27.json)

All admission uses existing shared compiler, numeric folders, path selection,
value evaluation, iteration and template dispatch. Controls pin document order,
ancestor/descendant exclusions, empty sets, position/size, mode isolation,
exact/one-short work limits, cancellation and fresh reuse. No new owner,
traversal backend, cache, resource authority, ABI or public selector was added.

ADR-0004 size review moved fixed context-leaf admission into its existing private
eligibility owner, without lint suppression. Axis-dispatch tests were separated
from pattern tests along their semantic responsibility: the new private sibling
module is 714 lines; the remaining pattern module retains its pattern and
child-kind controls. No runtime decomposition was needed.

## Recommendation

Accept B18 and authorize another bounded batch after review. Fresh first-refusal
counts: value-of 234, template 217, apply-templates 203, variable 166 and
for-each 122. These are blocker observations, not predicted case gains.
Inspect full unchanged cases before choosing another slice. axes15 and axes116
look small at their first refusal but require multiple additional axes,
construction or composed expressions; do not widen blindly into those families.
Prefer the next self-contained reusable value/template/iteration gap under the
existing ownership decisions. Retain all early-stop rules.

Changes remain uncommitted. This review does not authorize another batch or promotion.
