# B25 completion review

Date: 2026-11-05. **30/30 semantic slices complete; awaiting maintainer review.**
R0 remains9/9, with no new promotion/default/public/conformance decision.

## Outcome

- Selected XSLT1 processor / strict preprocessing: **986 -> 1,039 / 3,173 (+53)**.
- Ordinary declaration-driven baseline: **2,504 / 3,173 (78.92%)**, unchanged;
  every completed-slice ordinary report remained byte-identical.
- No unexplained regression or unresolved provisional blocker. C01/C02/C03 closed.
- Final focused272 passed/1 ignored; workspace2597 passed/105 ignored.
  Formatting, Clippy, tests, docs, local links, conformance checks, both complete
  conserved OASIS replays and WASM pass.
- No next batch started. Pending work since `58d695ba` remains uncommitted.

These are distinct profiles, not additive coverage and not a conformance claim.

## Slice movement

Each slice retained its declared exclusions and separate full replays. Detailed
unchanged-case identities, disposition changes and source hashes are linked from
the [progress record](b25-progress-2026-11-04.md) and
[authoritative register](../breadth-workflow.md).

| Slice | Bounded semantic family | Exact gain |
| --- | --- | ---: |
| S1 | Literal ID iteration | 2 |
| S2 | Descendant PI iteration; copy54 advances to copy guard | 0 |
| S3 | Source-path ID iteration | 2 |
| S4 | Literal key child value | 1 |
| S5 | Key positional child values | 3 |
| S6 | Key last position | 1 |
| S7 | Key position-equality child values | 3 |
| S8 | Reversed key last-position equality | 1 |
| S9 | Key declaration child use | 9 |
| S10 | Count of literal key selection | 1 |
| S11 | Explicit child existence predicate | 1 |
| S12 | Ancestor / ancestor-or-self existence | 2 |
| S13 | Explicit attribute existence | 1 |
| S14 | Descendant-or-self existence | 1 |
| S15 | Explicit parent existence | 1 |
| S16 | Literal number positional predicate | 1 |
| S17 | Bounded Boolean/literal equality | 2 |
| S18 | Positional ancestor-or-self text | 1 |
| S19 | Child numeric/string literal equality | 1 |
| S20 | Attribute absence then last position | 2 |
| S21 | Name of final preceding element | 1 |
| S22 | Literal substring nonfinite division arguments | 5 |
| S23 | Explicit attribute-axis reads | 2 |
| S24 | Literal floor positional predicate | 1 |
| S25 | Boolean following-sibling existence | 1 |
| S26 | Source-path plus integer concat | 1 |
| S27 | Bounded constant integer positions | 2 |
| S28 | Descendant wildcard/string equality or inequality | 2 |
| S29 | Following-sibling wildcard/integer equality or inequality | 1 |
| S30 | Sibling/descendant node-set string equality | 1 |

The sole zero-gain slice removed a named iteration refusal and exposed the next
copy guard; it did not trigger an adjacent copy implementation. Successful final
slices increased initialization/success/exact counts without moving mismatches.
Expected-error credits, unsupported behavior and other terminal categories remain
separate in the conserved reports; no fixtures or comparison rules were changed.

## Blockers and controls

C01's selected ID policy-lowering issue was repaired under maintainer approval.
C02 preserved NaN and XML-whitespace numeric conversion in the existing shared
numeric predicate consumers and routed their string work through caller controls.
C03 routed the sibling/descendant string comparison through those same existing
controlled accessors. Each stop/approval/repair remains recorded; neither repair
was counted as a new semantic breadth slice. C02/C03 independent repair replays
had no corpus movement before S29/S30 admission.

The shared control diagnostic remains request/domain scoped with no source
location; the integration checks exact parity rather than asserting newly invented
source provenance. Unexamined string-consumer idioms remain possible future audit
leads, not measured defects or a warrant for broad rewriting in this batch.

- [C02 and S29 evidence](b25-s29-progress-2026-11-05.md)
- [C03 and S30 evidence](b25-s30-progress-2026-11-05.md)
- [Final selected report](b25-s30-selected-report-2026-11-05.txt)
- [Final ordinary report](b25-s30-baseline-report-2026-11-05.txt)
- [Final source/run identity](b25-s30-run-identity-2026-11-05.json)

## Recommended next action

Accept B25 and authorize another bounded batch under the existing30-slice
workflow, starting from a fresh value/iteration ranking rather than continuing
predicate expansion because it is nearby. Concrete unchanged candidates include
idkey13's count(div) and copy40's literal key iteration; inspect existing shared
semantics, guards and control requirements before selecting either scope.

The [re-ranked source snippets](b25-completion-ranking-2026-11-05.txt) were generated
by `.workbench/b07-rank.ps1` against the final selected trace. Among successfully
mapped non-error source snippets there are134 value-of and88 for-each refusals;
larger template/variable families are not automatically authorized. This is a
filtered ranking aid (unique filenames and valid source spans), not a complete
failure denominator or a promise of case yield.

No new architecture, resource authority, construction ownership, public selector,
default or promotion is recommended here. Continue to stop for concrete blockers.

## Maintainer disposition

Accepted on2026-11-05; all pending B25 work committed as `a3668428`. B26 is
authorized under the existing30-slice interval. The uncommitted/review-pending
statements above describe this record's original completion checkpoint.
