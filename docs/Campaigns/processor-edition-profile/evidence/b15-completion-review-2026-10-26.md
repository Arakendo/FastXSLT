# B15 completion review — 10/10

Status: complete; stopped for maintainer review. No eleventh slice started.
Maintainer authorized continuation on 2026-10-26 after B14. Prior completed
B13/B14 work was committed as `4df75bf0`; B15 changes remain uncommitted for review.
No push was requested or performed.

Selected legacy processor / strict-1.0 preprocessing: **695 → 724 / 3,173
exact (+29)**. Ordinary declaration-driven / modern-preprocessing baseline:
**2,504 / 3,173 unchanged (78.92%)**. These are independent conserved reports;
selected gains do not raise the ordinary baseline or establish conformance.

## Closed slices

| Slice | Bounded value-expression admission | Exact gain | Newly exact Lotus cases |
| --- | --- | ---: | --- |
| S1 | Context translate with literal mappings | +1 | dflt04 |
| S2 | Context contains with literal needle | +2 | string129/130 |
| S3 | contains of two relative named-child paths | +4 | string125–128 |
| S4 | count(*) | +1 | position06 |
| S5 | Position/size equality with focus or unsigned u32 | +5 | position01/12/13/14/24 |
| S6 | Single named child with unsigned numeric position predicate | +6 | position15/16/17/19/20/21 |
| S7 | Single text() child with numeric position predicate | +2 | position22/23 |
| S8 | Single wildcard child with numeric position predicate | +6 | position02/25/26/28/29/30 |
| S9 | lang with one quoted literal | +1 | boolean08 |
| S10 | Bare qualified attribute read | +1 | attribset20 |

[Preimplementation declarations and per-slice closure](b15-progress-2026-10-26.md)
preserve exact scope, exclusions and stopping conditions. Position predicates
admit only unsigned-u32 bare numbers or `position()=N`; no arbitrary predicate,
path-composition or iteration expansion follows. Qualified attributes reuse
stylesheet static namespace resolution; construction remains excluded.

## Semantics, dispositions and controls

All execution semantics remain in existing shared compiler/runtime owners.
Production changes are limited to selected-profile eligibility; no alternate
evaluator, default, authority, public API, wire/ABI or profile claim changed.
Focused coverage pins first-node conversion rather than pairwise contains,
Unicode translation/deletion, namespace identity and rebinding, language
inheritance/reset, effective whitespace views, focus restoration, structured
unbound-prefix failure, cancellation, budgets and successful reuse.

Selected initialization rises **739 → 768**, successful execution **728 → 757**,
and initialization failures fall **2,431 → 2,402**. All other counter values
remain unchanged, including two XML mismatches, eleven execution failures,
118 separately reported expected-error credits, ten normalized non-XML matches,
and harness exclusions. S2 also reclassifies string130 in the DTD frontier from
unsupported-declaration-semantics to parsed-single-external-subset because its
instruction now compiles; no XML/DTD or resource-access code changed.
All ten ordinary reports are byte-for-byte identical to B14-S10.

There are **no unresolved provisional blockers or unexplained regressions**.
The no-gain/no-risk-closure streak is zero. Initial verification caught stale
negative assertions for newly admitted forms and an editing-tool default-encoding
error in existing Unicode tests. Original UTF-8 test text was restored from the
commit and the gates rerun. A helper assuming nonempty result output was replaced
for the root-empty text selection with controls on the actual element-focused
selection. None of these changed corpus fixtures, expected outputs or controls.

## Verification and source identity

Each slice completed focused checks, full selected/ordinary replays, repository
verification and official WASM build before the next slice began. Final gates:

- 61 focused value-breadth tests, including ten B15 additions, passed.
- 2,412 workspace tests passed; 105 manual probes remain ignored.
- Formatting, Clippy, docs, Markdown links, pinned-corpus inventory and unsafe
  surface checks passed.
- `wasm32-unknown-unknown` build passed.

[Final selected report](b15-s10-selected-report-2026-10-26.txt),
[ordinary report](b15-s10-baseline-report-2026-10-26.txt), and
[run/source/toolchain identity](b15-s10-run-identity-2026-10-26.json)
retain the reproducible measurement. Every prior slice has its own reports and
identity manifest. No performance benchmark was run or improvement claimed.

ADR-0004 cohesion check: the eligibility additions stay in the existing private
value-admission owner. Source-value tests now occupy 921 lines and retain their
shared input/control helpers; no new layer or ownership dependency was introduced.
This does not authorize further growth without renewed cohesion review.

## Recommended next action

Accept B15 and, if desired, authorize the next finite batch with fresh ranking.
Final first-refusal leaders are value-of310, template250, apply-templates208,
variable166 and for-each128. These counts estimate no guaranteed case yield.
Inspect concrete value/iteration refusals before extending recently edited
families. Construction, ownership, policy, security and resource-control seams
retain the earlier-review requirement. The ten-slice register remains stopped
until maintainer disposition; R0 remains9/9 closed and unchanged.
