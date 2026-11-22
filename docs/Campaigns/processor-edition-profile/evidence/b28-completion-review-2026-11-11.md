# B28 completion review

Date: 2026-11-11. **30/30 bounded breadth slices complete; accepted for continuation on 2026-11-11.**
Authority: [live register](../breadth-workflow.md),
[ADR-0026](../../../ADR/ADR-0026-evidence-gated-profile-promotion-and-frontier-progress.md).
R0 remains9/9; no default, public API, supported-profile promotion or conformance claim.

## Outcome

- Selected legacy processor / strict preprocessing: **1137→1180/3173 exact (+43)**.
- Ordinary baseline: **2504/3173 exact (78.92%)**, unchanged. All30 independently
  replayed reports have one identical SHA256 hash.
- Initialized1189→1233; successful executions1175→1219; initialization
  failures1981→1937. Expected-error credits122, execution failures14 and
  mismatches5 unchanged. Unusable-reference exclusions10→11: Output84429 now
  executes but has no usable comparison oracle and earns no exact credit.
- No unexplained regression or unresolved provisional blocker. S20's shared
  parser scope was held for explicit authorization, then implemented and closed.

## Slice movement

| Slices | Bounded family | Exact gain |
| --- | --- | --- |
| S1–S7 | Predicates, attribute names, literal conversion, indexed values |+7|
| S8–S17 | Current focus, string/count conversions and sibling predicates |+19|
| S18–S24 | Comment lexical form, indexed iteration, unions and parent names |+5|
| S25–S30 | Child/self node counts, parent/ancestor and rooted wildcard iteration |+12|

The [per-slice progress table](b28-progress-2026-11-09.md) preserves every changed
case, declared exclusion, gate count and raw report/identity link. No-gain slices
closed named guards: S3, S15, S18, S23, S25 and S28. S30 also advances variable49
and three expected-error fixtures to later guards without granting error credits.

## Correctness and architectural controls

All breadth uses shared compiler/runtime semantics. Tests cover effective
whitespace views, document/attribute focus and qualified names, order/identity,
legacy conversions, local versions1/2/3, exact/one-less work limits, cancellation,
failure cleanup and reuse where applicable. Fixtures/comparison rules are unchanged.
Unsupported behavior remains explicit; no fixture-specific fallback exists.

The initial S20 admission-only candidate was withdrawn when shared grouped
numeric filtering was missing. Following maintainer authorization, the parser
was extended only for simple location paths. A preflight QT3 error-timing
regression was corrected by narrowing recognition; the unchanged QT3 witness
and full gates pass. This is a closed correction, not an unreported regression.
Historical refusal tests for newly admitted expressions were updated with
positive coverage and still-excluded neighboring forms. Mechanical preflight
corrections and the zero-test UTF-8 write attempt remain disclosed in progress.

ADR-0004 review extracted selection eligibility into a private subject module;
node-kind counts subsequently joined that owner. Parent1973 lines, child199 lines
at S28; no evaluator, runtime state, authority or cross-layer dependency moved.

## Verification

Each completed slice passed formatting, Clippy, workspace tests, documentation,
Markdown links, corpus provenance/inventory/conformance gates, both full3173-case
replays and the official WASM build. Final focused suite: **364 passed,1 ignored**;
workspace: **2692 passed,105 ignored**. All491 captured source/script/catalog
identities match the final run. Raw final evidence:
[selected](b28-s30-selected-report-2026-11-11.txt),
[ordinary](b28-s30-baseline-report-2026-11-11.txt),
[identity](b28-s30-run-identity-2026-11-11.json).

## Recommendation

Accept B28 and authorize another bounded batch under the existing workflow.
Re-rank first: remaining broad first-refusal families include templates,
variables, dispatch, output, sorting and numbering, while smaller value/count
families remain independently testable. Prefer concrete reusable low-risk
integration; do not widen construction, ownership or policy to follow a large
count. The selected profile remains incomplete and separate from the ordinary
baseline. Maintainer subsequently accepted continuation; work committed as `34b9d44b`. B29 is separately scoped in the live register.
