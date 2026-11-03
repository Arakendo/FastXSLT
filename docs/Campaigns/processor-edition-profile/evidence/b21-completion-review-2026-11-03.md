# B21 completion review - 2026-11-03

Status: **10/10 complete; stopped for maintainer review** under the
[workflow](../breadth-workflow.md) and ADR-0026. No B22 or eleventh slice started.
Maintainer continuation authorized this batch; it did not authorize commit/push.
[Detailed progress, original declarations and evidence](b21-progress-2026-10-29.md).

## Corpus movement

Fixed selected legacy processor / strict-1.0 preprocessing: **887 to 915 exact
matches out of 3,173 (+28)**. Ordinary declaration-driven / modern baseline:
**2,504/3,173 (78.92%), unchanged**. These are separate profiles, not additive
conformance evidence. S1-S4 completed on 2026-10-29; S5-S10 on 2026-11-03.

| Slice | Bounded semantic family and unchanged cases | Gain | Selected total |
| --- | --- | ---: | ---: |
| S1 | Self-element named existence; axes63/64 | +2 | 889 |
| S2 | Ordered attribute filter then position then named child; position04/35/36/38/39/40 | +6 | 895 |
| S3 | Attribute existence with original child position; position03/32/33/34 | +4 | 899 |
| S4 | Opposite sibling compositions; axes70/75 | +2 | 901 |
| S5 | Rooted descendant-element wildcard; axes82, Microsoft/Attributes__89433 | +2 | 903 |
| S6 | Parent-relative named descendants; axes47 | +1 | 904 |
| S7 | First sibling step indexed; axes71/76 | +2 | 906 |
| S8 | Both sibling steps indexed; axes72/77 | +2 | 908 |
| S9 | Attribute parent/ancestor paths; axes87/96/97 | +3 | 911 |
| S10 | Empty child/descendant/sibling axes from attributes; axes94/95/101/102 | +4 | 915 |

Initialized cases: **931 to 959**; successful executions: **920 to 948**;
initialization failures: **2,239 to 2,211**. Mismatches remain **2**, execution
failures **11**, separate expected-error credits **118**. All other terminal
counters unchanged. No unexplained regression, new failure or denominator change.
Three S5 cases advance to later unsupported guards, explicitly uncredited in
the progress record; other resumed slices only remove their named refusals.

All ten ordinary reports share SHA-256
`BC92D11943D8E713DAA761F3E90AE9BB99DA1DD9DDFA71EDD1DC501029FE00DD`,
identical to B20. Final [selected report](b21-s10-selected-report-2026-11-03.txt),
[ordinary report](b21-s10-baseline-report-2026-11-03.txt), and
[source/toolchain identity](b21-s10-run-identity-2026-11-03.json).

## Semantics, controls and scope

All slices reuse shared compiler/runtime behavior. No new evaluator, source
ownership, resource authority, public API, default, wire/ABI or profile claim.
Predicates are tested in the appropriate context: ordered filters differ from
combined predicates, and reverse-axis proximity precedes document-order output.
Tests pin namespace distinctions, empty/attribute/document focus, nested matches,
deduplication, position/size, modes and caller restoration, exact/one-less work
budgets, cancellation and reuse across declared versions 1/2/3.

Empty attribute-axis results still use charged shared traversal. They are not
fixture-specific or constant-folded exceptions. Adjacent predicates, larger
compositions and ownership/construction features remain guarded. Expected corpus
bytes and comparison rules are unchanged.

S5 test scaffolding needed correction (unsupported context iteration and an
accidental old positive-selector edit); the full passing run follows both fixes.
S2 corrected a Clippy integer-literal style issue without suppression. These
were test/style corrections, not hidden semantic or corpus regressions.

ADR-0004 maintenance: the positional tests were extracted from the approximately
1,000-line source-string test module into its private child; shared test helpers
remain private. New attribute-origin composition tests form a cohesive private
child of composed-axis tests. No production cross-layer dependency was added.

No provisional architecture, correctness, security or authority blocker.
Consecutive no-gain/no-risk-closure streak **0**; R0 remains **9/9 closed**.

## Verification

Every slice completed focused tests, full repository verification, both complete
3,173-case replays and the official WASM build. Final results:

- Focused selected-entry suite: **184 passed, 1 ignored**.
- Workspace/all-features: **2,501 passed, 105 ignored**.
- Formatting, Clippy with warnings denied, documentation and Markdown links: pass.
- Unsafe boundary, corpus inventory/provenance and conformance checks: pass.
- `fastxslt-wasm-workbench`, `wasm32-unknown-unknown`: pass.

## Recommended next action

Accept B21 and authorize a new bounded batch after a fresh frontier ranking.
Latest first refusals: template 217, value-of 210, variable 168, apply-templates
157, output 118, for-each 113. These counts are not projected exact gains.
Compare complete value/iteration and dispatch fixtures before selecting scope;
filtered node-set comparisons and longer axis chains remain separate unadmitted
work. Do not continue axes solely because their code is familiar. Existing
ownership/construction/security and standards-policy review triggers persist.

All B20/B21 changes remain uncommitted. No further semantic slice is underway.
