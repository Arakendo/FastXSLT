# B14 completion review — 10/10

Status: complete; stopped for maintainer review. No S11 is authorized by B14.
The approved C01 repair is closed and counts zero breadth slices.

Selected legacy processor / strict-1.0 preprocessing: **684 → 695 / 3,173
exact (+11)**. Ordinary declaration-driven / modern-preprocessing baseline:
**2,504 / 3,173 unchanged (78.92%)**. These are separate measurements, not
additive coverage or a conformance claim. Original fixtures and comparisons
remain unchanged.

## Ten bounded slices

| Slice | Admitted conditional scope | Exact gain | Named outcome |
| --- | --- | ---: | --- |
| S1 | position()/last() equality and inequality | +2 | position11 and Microsoft PositionAndLastComparisonShouldBeEqual leave frontier |
| S2 | Focus equality against unsigned u32 literal, either order | 0 | position27/31 advance to distinct guarded expressions |
| S3 | Finite numeric literal equality and greater-than | 0 | conditional10 advances to string equality; conditional21/22 to modulo |
| S4 | Literal string EBV and bounded literal string equality | +1 | conditional10 exact; conditional11 reaches numeric EBV |
| S5 | Unsigned u32 literal EBV | +1 | conditional11 exact; Microsoft bvt094 reaches local variable |
| S6 | Named attribute/string equality | +3 | conditional02/03/16 leave frontier |
| S7 | Current-node/string equality | +2 | conditional12/13 leave frontier; conditional19 reaches sibling/name expression |
| S8 | Relative named-child path/string equality | +1 | conditional01 leaves frontier |
| S9 | Named-child path terminal attribute/string equality | 0 | attribset17 reaches excluded attribute construction |
| S10 | Named-child terminal [.='literal'] predicate EBV | +1 | conditional14 leaves frontier |

[Declarations and per-slice results](b14-progress-2026-10-25.md) preserve the
scope/exclusions recorded before implementation. Shared compiler/runtime owners
remain authoritative. S2/S3/S9 closed named refusals despite no exact gain;
the no-gain/no-risk-closure streak is zero. Construction remains unsupported,
not a newly accepted feature or an unresolved mandatory blocker.

## Correctness and dispositions

[B14-C01 repair](b14-c01-repair-2026-10-25.md) corrects an older nested-conversion
folder that intercepted plain legacy numeric equality and compared canonical
decimal strings. The narrow finite-literal route now uses existing double
conversion/comparison. The initial exact-rational fallback hypothesis was wrong;
that attempted patch was withdrawn. The formerly manual precision witness is a
normal regression, with modern/legacy, failure/control and reuse checks. Both
repair-only reports were unchanged. No unresolved provisional blocker remains.

Across B14, initialization rises 728 → 739, successful execution 717 → 728,
and initialization failures fall 2,442 → 2,431. All other counter values are
unchanged: two XML mismatches, eleven execution failures, 118 separately reported
expected-error credits, ten normalized non-XML matches, and all exclusions.
There are no unexplained regressions. All twelve captured B14 ordinary reports
are byte-for-byte identical to the B13-S10 ordinary report.

S6's authoritative closure uses the **s6-final** reports after the quoted-equals
edge test; the earlier S6 reports are preserved preliminary observations, not
another slice. S7 improves only shared context-equality lexical admission for
quoted equals; the ordinary replay remains unchanged.

## Verification and reproducibility

Each slice passed focused tests, the full selected and ordinary replays,
repository verification and the official WASM build. Final verification:
**10 B14 focused tests; 2,402 workspace tests passed, 105 ignored**; formatting,
Clippy, documentation, Markdown links, inventory and unsafe-surface gates pass.
`wasm32-unknown-unknown` build passes. This is correctness verification, not a
performance measurement.

- [Final selected report](b14-s10-selected-report-2026-10-25.txt)
- [Final ordinary report](b14-s10-baseline-report-2026-10-25.txt)
- [Final run/source/toolchain identity](b14-s10-run-identity-2026-10-25.json)
- [Live batch register](../breadth-workflow.md)

## Recommended next action

Review B14, then authorize another finite batch if desired. Fresh final
first-refusal ranking is led by value-of (339), template (250), apply-templates
(208), variable (166) and for-each (128), versus only 25 if/when refusals.
These are first-refusal counts, not predicted gains or scope approval. Inspect
concrete value/iteration witnesses before continuing conditional grammar by
habit. Construction, ownership, standards-policy and control seams retain the
early-review boundary. No public/default/profile-promotion change is proposed.

Changes remain uncommitted; no commit or push was requested for this batch.
