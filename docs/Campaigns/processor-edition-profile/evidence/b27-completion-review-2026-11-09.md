# B27 completion review

Date:2026-11-09. **30/30 bounded breadth slices complete; accepted for continuation on2026-11-09.**
Authority: [live register](../breadth-workflow.md#b27-completion-3030-maintainer-review-required-2026-11-09),
[ADR-0026](../../../ADR/ADR-0026-evidence-gated-profile-promotion-and-frontier-progress.md).
R0 remains9/9. No promotion, public profile/API, default or conformance claim.

## Outcome

- Selected legacy processor / strict preprocessing: **1080→1137/3173 exact (+57)**.
- Ordinary baseline: **2504/3173 exact (78.92%)**, unchanged. All30 saved reports
  are byte-identical, independently verified after the final run.
- Selected initialized1129→1189, successful executions1118→1175,
  initialization failures2041→1981. Mismatches remain5. Three additional
  semantic expected-error credits (119→122) and execution failures (11→14) are
  recorded separately; they do not increase exact-output coverage.
- No unexplained regression or unresolved provisional blocker. C01 was held for
  maintainer review, explicitly approved, repaired and verified closed.

## Scope and movement

| Slices | Bounded family | Exact gain |
| --- | --- | --- |
| S1-S8 | Literal/source arithmetic and child equality integration |+8|
| S9-S14 | Qualified bounded source-path union dispatch |+14|
| S15-S23 | Literal/default formatting operands and picture forms |+21|
| S24-S28 | Attribute equality/existence Boolean iteration |+12|
| S29-S30 | Lexical name prefix/length iteration |+2|

Every slice's concrete unchanged cases, exclusions and stopping conditions are in
[progress and per-slice table](b27-progress-2026-11-06.md) and the live register.
Detailed later evidence: [formatting](b27-formatting-progress-2026-11-08.md),
[attribute predicates](b27-predicate-progress-2026-11-08.md),
[final four slices](b27-final-slices-2026-11-09.md).
S27-S30 gained10 this session, with only the corresponding initialization refusals
becoming successful exact results. No other counter/frontier changes occurred.

## Controls, boundaries and correction history

[B27-C01 repair](b27-c01-repair-2026-11-08.md) preserves legacy operand types and
conversion/diagnostic precedence through shared formatting semantics. Its
post-repair replays were unchanged; the former failing witness now passes normally.

Ordinary breadth reuses shared parsing/evaluation rather than introducing another
interpreter. Controls pin exact/one-less budgets, cancellation, no partial results,
reuse, focus, namespace distinctions and effective whitespace views. Local version
declarations do not choose processor policy. Original fixtures and comparisons
are unchanged. Construction/ownership, new authority, public/default behavior and
promotion remain review triggers. Named decimal formats, arbitrary picture grammar,
unsupported mixed selector roles and wider expression grammar remain guarded.

Documented nonsemantic preflights included scripted guard-edit misses, a private
test-module path correction and Clippy/newline formatting corrections. Corrected
full gates were run; zero-test attempts were never counted as validation.

ADR-0004 extraction keeps attribute-Boolean eligibility in a private child module;
shared operator splitting does not evaluate expressions there. Attribute-Boolean
and lexical-name tests now have private subject owners, preserving existing
helpers/assertions. No new cross-layer dependency or runtime ownership was added.

## Verification

Every slice passed focused tests, repository gates, both conserved3173-case replays
and official WASM build. Final focused334 passed/1 ignored; workspace2661 passed/
105 ignored. Formatting, Clippy, docs, Markdown links and corpus provenance/inventory
checks pass. All484 final source/script/catalog identities match the capture.

Final artifacts: [selected](b27-s30-selected-report-2026-11-09.txt),
[ordinary](b27-s30-baseline-report-2026-11-09.txt),
[identity](b27-s30-run-identity-2026-11-09.json).
No processes remain active. Changes remain uncommitted.

## Requested disposition

**Recommend accepting B27 and authorizing another bounded batch.** Begin with a
fresh refusal ranking rather than assuming predicates or formatting must continue.
Preserve the thirty-slice ceiling and all earlier-stop triggers. Unsupported is
still valid; no conformance/default/public promotion is requested.

Work stops here because the maintainer-approved workflow requires review at30/30,
not because a new architectural decision or unresolved defect has appeared.

Maintainer continuation on2026-11-09 accepted B27 and authorized B28 under the same
thirty-slice/early-stop workflow. This does not authorize defaults or promotion.
