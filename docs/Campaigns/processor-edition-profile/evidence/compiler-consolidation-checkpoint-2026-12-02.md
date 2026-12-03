# Compiler consolidation checkpoint — 2026-12-02

Status: C1 complete; Boolean composition shared with unchanged admission and reports.
B31 accepted by maintainer on 2026-12-02 and committed as e9e2d2fe.
Authority: [ADR-0023](../../../ADR/ADR-0023-compilation-scoped-stylesheet-preprocessing-profiles.md),
[ADR-0025](../../../ADR/ADR-0025-compilation-graph-scoped-processor-edition-policy.md),
[ADR-0004](../../../ADR/ADR-0004-source-unit-cohesion-size-pressure-and-decomposition.md).

## Fixed scope and exit

Share recognition/assembly of Boolean and/or/not between ordinary compilation
and selected-policy compilation. Keep edition-specific leaf handling, deferred
failure policy, static binding checks, selected 4096-byte/32-depth admission
limits and ordinary error propagation unchanged. No new admitted expressions,
new AST/evaluator, public contract, preprocessing behavior or profile defaults.
This is a consolidation checkpoint, not B32 breadth.

Exit after focused operator/error-order and selected timing/depth tests, full
repository gates, both unchanged 3173-case reports and WASM. Stop on any unexplained
disposition difference. Broader admission consolidation is a later checkpoint;
this one does not claim to remove the entire parallel admission grammar.

## Ownership and decomposition

Ordinary compile_composition and selected boolean_call_timing::parse currently
both recognize Boolean composition and construct the same BooleanExpression IR.
A private shared composition owner will preserve left-before-right compilation
and callback failure propagation. Its two callers supply their existing operand
compilation and metadata combination. Selected contains-call metadata is an
admission fact, not a new evaluation rule. Runtime evaluation remains untouched.

The shared extraction is justified by duplicated responsibility rather than line
count. Value eligibility (2867 lines across its files at inspection) and selected
instruction routing remain separate recorded debt. Do not remove their guards
or fold them into this refactor merely to reduce file sizes.

Baseline: selected legacy/strict 1347 exact; ordinary 2504 exact; expected-error
credits and all dispositions remain independently compared with B31 S30.

## C1 result

The ordinary Boolean compiler and selected Boolean call-timing path now invoke
one private composition helper for and/or/not recognition, operand sequencing,
and IR assembly. The ordinary caller carries unit metadata; the selected caller
carries its existing contains-call flag. Callbacks preserve each caller's leaf
admission and error handling. Selected recursive entry still enforces depth32;
its outer entry still enforces4096 bytes and validates variable bindings and
static/deferred arity behavior. No guard was removed to obtain parity.

The old selected composition parser is retained only as a test reference. Across
214 expressions and three version contexts, all642 comparisons preserve IR,
provenance and contains-call metadata. The shared helper also pins precedence,
left-before-right visits, original error propagation and no callback for leaves.
Existing selected timing, short-circuit, binding and depth tests pass unchanged.

Full verification: **2790 workspace tests passed,105 ignored**; selected focused
suite458 passed,1 ignored. Formatting, Clippy, docs, local links, unsafe/corpus
checks and official WASM build pass. Both full3173 reports are **byte-identical**
to B31 S30, including dispositions, diagnostic examples and expected-error credits:
selected1347, ordinary2504. All497 captured source/script/catalog hashes match.

- [Selected report](compiler-consolidation-c1-selected-report-2026-12-02.txt)
- [Ordinary report](compiler-consolidation-c1-baseline-report-2026-12-02.txt)
- [Source identity](compiler-consolidation-c1-run-identity-2026-12-02.json)

## Remaining consolidation boundary

| Responsibility | Disposition after C1 |
| --- | --- |
| Canonical strict/modern preprocessing | Keep its graph-scoped owner; untouched |
| Processor interpretation, recognition and error timing | Required policy, not disposable scaffolding |
| Boolean and/or/not recognition and assembly | Shared after C1 |
| Selected leaf eligibility and contains-call bookkeeping | Still separate; retained to preserve admission |
| String-shaped value eligibility | Remaining duplicated recognition debt; not removed |
| Selected instruction routing/binding validation | Review incrementally; shared sequence assembly already reused |
| Runtime evaluation and namespace/source ownership | Shared and unchanged by C1 |

Next useful checkpoint: inventory one bounded value-eligibility family against
its shared recognizer, identify which checks express policy versus temporary
coverage, and consolidate only where refusal/error ordering can be preserved.
Do not replace the whole admission layer with unrestricted shared compilation.
A guard retires when its responsibility is enforced by the shared policy-aware
owner with parity evidence, not merely because both paths produce the same IR.
C1 is not a claim that the entire compiler front end has been consolidated.

Implementation changes after e9e2d2fe remain uncommitted. No push performed.
